//! Push dispatcher: sends unpushed `notifications` rows to the user's devices
//! in the user's locale, honouring per-channel preferences (plan 13.2).

use adapters::push::{PushError, PushMessage};
use serde_json::Value;
use uuid::Uuid;

use crate::{AppState, notify::kind};

/// Android channel for a notification type.
pub fn channel(kind: &str) -> &'static str {
    match kind {
        k if k.starts_with("request_") => "requests",
        kind::LISTING_APPROVED | kind::LISTING_REJECTED => "moderation",
        _ => "general",
    }
}

/// In-app route the tap opens.
pub fn deep_link(kind: &str, payload: &Value) -> String {
    let id = |k: &str| payload[k].as_str().unwrap_or_default().to_owned();
    match kind {
        k if k.starts_with("request_") => format!("/requests/{}", id("request_id")),
        k if k.starts_with("listing_") => format!("/listings/{}", id("listing_id")),
        k if k.starts_with("mandate_") => "/mandates".into(),
        kind::REVIEW_RECEIVED => "/profile".into(),
        kind::APP_UPDATE_AVAILABLE => "/update".into(),
        _ => "/inbox".into(),
    }
}

/// Title and body in `locale` (`ar` or `fr`).
pub fn render(kind: &str, payload: &Value, locale: &str) -> (String, String) {
    let fr = locale == "fr";
    let title = payload["title"].as_str().unwrap_or_default();
    let reason = payload["reason"].as_str().unwrap_or_default();
    let version = payload["version_name"].as_str().unwrap_or_default();
    let request = match (payload["request_type"].as_str().unwrap_or_default(), fr) {
        ("pre_order", false) => "طلب مسبق",
        ("pre_order", true) => "Pré-commande",
        ("inspection", false) => "طلب معاينة",
        ("inspection", true) => "Demande d'inspection",
        (_, false) => "استفسار",
        (_, true) => "Demande d'information",
    };
    let (t, b): (&str, String) = match (kind, fr) {
        (kind::MANDATE_REQUESTED, false) => ("طلب وكالة جديد", "فلاح يطلب أن تمثله".into()),
        (kind::MANDATE_REQUESTED, true) => (
            "Nouvelle demande de mandat",
            "Un agriculteur souhaite que vous le représentiez".into(),
        ),
        (kind::MANDATE_ACCEPTED, false) => ("تم قبول الوكالة", "الوكيل وافق على تمثيلك".into()),
        (kind::MANDATE_ACCEPTED, true) => (
            "Mandat accepté",
            "L'agent a accepté de vous représenter".into(),
        ),
        (kind::MANDATE_DECLINED, false) => ("تم رفض الوكالة", "الوكيل لم يقبل الطلب".into()),
        (kind::MANDATE_DECLINED, true) => ("Mandat refusé", "L'agent a refusé la demande".into()),
        (kind::MANDATE_ENDED, false) => ("انتهت الوكالة", "تم إنهاء الوكالة".into()),
        (kind::MANDATE_ENDED, true) => ("Mandat terminé", "Le mandat a pris fin".into()),
        (kind::LISTING_APPROVED, false) => ("تمت الموافقة على إعلانك", title.into()),
        (kind::LISTING_APPROVED, true) => ("Annonce approuvée", title.into()),
        (kind::LISTING_REJECTED, false) => ("تم رفض إعلانك", format!("{title} — {reason}")),
        (kind::LISTING_REJECTED, true) => ("Annonce refusée", format!("{title} — {reason}")),
        (kind::REQUEST_RECEIVED, false) => ("طلب جديد", request.into()),
        (kind::REQUEST_RECEIVED, true) => ("Nouvelle demande", request.into()),
        (kind::REQUEST_ACCEPTED, false) => {
            ("تم قبول طلبك", format!("{request} — يمكنك الآن التواصل"))
        }
        (kind::REQUEST_ACCEPTED, true) => (
            "Demande acceptée",
            format!("{request} — vous pouvez maintenant prendre contact"),
        ),
        (kind::REQUEST_REJECTED, false) => ("تم رفض طلبك", request.into()),
        (kind::REQUEST_REJECTED, true) => ("Demande refusée", request.into()),
        (kind::REQUEST_CANCELLED, false) => ("تم إلغاء الطلب", request.into()),
        (kind::REQUEST_CANCELLED, true) => ("Demande annulée", request.into()),
        (kind::REQUEST_COMPLETED, false) => ("اكتمل الطلب", "يمكنك ترك تقييم".into()),
        (kind::REQUEST_COMPLETED, true) => {
            ("Demande terminée", "Vous pouvez laisser un avis".into())
        }
        (kind::REVIEW_RECEIVED, false) => ("تقييم جديد", "حصلت على تقييم جديد".into()),
        (kind::REVIEW_RECEIVED, true) => ("Nouvel avis", "Vous avez reçu un nouvel avis".into()),
        (kind::APP_UPDATE_AVAILABLE, false) => ("تحديث جديد متوفر", format!("الإصدار {version}")),
        (kind::APP_UPDATE_AVAILABLE, true) => {
            ("Mise à jour disponible", format!("Version {version}"))
        }
        (_, false) => ("منتوج بلادي", "لديك إشعار جديد".into()),
        (_, true) => (
            "Mantoudj Bladi",
            "Vous avez une nouvelle notification".into(),
        ),
    };
    (t.to_owned(), b)
}

#[derive(sqlx::FromRow)]
struct Pending {
    id: Uuid,
    user_id: Uuid,
    #[sqlx(rename = "type")]
    kind: String,
    payload: Value,
    locale: String,
    prefs: Value,
    /// Same user, type and payload already pushed in the last minute.
    duplicate: bool,
}

/// Sends one batch; returns how many notifications were handled.
pub async fn dispatch_once(state: &AppState) -> anyhow::Result<usize> {
    let mut tx = state.db.begin().await?;
    let rows: Vec<Pending> = sqlx::query_as(
        "SELECT n.id, n.user_id, n.type, n.payload, u.locale, u.notification_prefs AS prefs,
                EXISTS (SELECT 1 FROM notifications o WHERE o.user_id = n.user_id AND o.type = n.type
                        AND o.payload = n.payload AND o.id <> n.id
                        AND o.pushed_at > now() - interval '1 minute') AS duplicate
         FROM notifications n JOIN users u ON u.id = n.user_id
         WHERE n.pushed_at IS NULL
         ORDER BY n.created_at LIMIT 100
         FOR UPDATE OF n SKIP LOCKED",
    )
    .fetch_all(&mut *tx)
    .await?;

    for n in &rows {
        let ch = channel(&n.kind);
        let wanted = n.prefs[ch].as_bool().unwrap_or(true) && !n.duplicate;
        if wanted {
            let devices: Vec<(Uuid, String)> =
                sqlx::query_as("SELECT id, fcm_token FROM devices WHERE user_id = $1")
                    .bind(n.user_id)
                    .fetch_all(&mut *tx)
                    .await?;
            let (title, body) = render(&n.kind, &n.payload, &n.locale);
            let msg = PushMessage {
                title,
                body,
                channel: ch,
                data: vec![
                    ("type".into(), n.kind.clone()),
                    ("notification_id".into(), n.id.to_string()),
                    ("deep_link".into(), deep_link(&n.kind, &n.payload)),
                ],
            };
            for (device_id, token) in devices {
                match state.push.send(&token, &msg).await {
                    Ok(()) => {}
                    Err(PushError::Unregistered) => {
                        sqlx::query("DELETE FROM devices WHERE id = $1")
                            .bind(device_id)
                            .execute(&mut *tx)
                            .await?;
                    }
                    Err(e) => tracing::warn!(error = %e, "push failed"),
                }
            }
        }
        sqlx::query("UPDATE notifications SET pushed_at = now() WHERE id = $1")
            .bind(n.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(rows.len())
}
