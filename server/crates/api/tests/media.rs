mod common;

use axum::{body::Body, http::Request};
use common::{TestApp, json, seed_geo};
use serde_json::{Value, json};
use sqlx::PgPool;

fn jpeg(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        image::Rgb([(x % 256) as u8, (y % 256) as u8, 90])
    });
    let mut out = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(
            &mut std::io::Cursor::new(&mut out),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    out
}

fn multipart(field: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = "----mfbtestboundary";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"photo.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

async fn upload(
    app: &TestApp,
    token: &str,
    field: &str,
    bytes: &[u8],
) -> axum::http::Response<Body> {
    let (ct, body) = multipart(field, bytes);
    app.send(
        Request::post("/v1/media/images")
            .header("authorization", format!("Bearer {token}"))
            .header("content-type", ct)
            .body(Body::from(body))
            .unwrap(),
    )
    .await
}

async fn setup(db: &PgPool) -> (TestApp, String) {
    seed_geo(db).await;
    sqlx::query(
        "INSERT INTO crop_types (key, name_ar, name_fr) VALUES ('tomato', 'طماطم', 'Tomate')",
    )
    .execute(db)
    .await
    .unwrap();
    let app = TestApp::new(db.clone());
    let farmer = app.onboarded("0660000001", "farmer").await;
    (app, farmer)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn upload_stores_six_variant_files(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let res = upload(&app, &farmer, "file", &jpeg(2000, 1500)).await;
    assert_eq!(res.status(), 201);
    let m = json(res).await;
    assert_eq!(m["width"], 2000);
    assert_eq!(m["card"]["width"], 720);
    assert_eq!(m["card"]["height"], 540);
    assert!(m["blurhash"].as_str().unwrap().len() >= 6);
    let card = m["card"]["avif"].as_str().unwrap();
    assert!(card.starts_with("https://media.test/img/"), "{card}");

    let files: Vec<_> = walk(app.media_dir.path());
    assert_eq!(files.len(), 6, "{files:?}");
    for name in [
        "thumb.avif",
        "thumb.webp",
        "card.avif",
        "card.webp",
        "full.avif",
        "full.webp",
    ] {
        assert!(files.iter().any(|f| f.ends_with(name)), "{name}");
    }
}

fn walk(dir: &std::path::Path) -> Vec<String> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p.to_string_lossy().into_owned());
        }
    }
    out
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn upload_rejects_bad_input(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let res = upload(&app, &farmer, "file", b"GIF89a not supported").await;
    assert_eq!(res.status(), 415);
    assert_eq!(json(res).await["code"], "unsupported_format");
    let res = upload(&app, &farmer, "other", &jpeg(10, 10)).await;
    assert_eq!(res.status(), 422);
    let res = upload(&app, &farmer, "file", b"\xFF\xD8\xFF\xE0 truncated jpeg").await;
    assert_eq!(json(res).await["fields"][0]["code"], "unreadable_image");
    // Signed-out uploads are refused.
    let (ct, body) = multipart("file", &jpeg(10, 10));
    let res = app
        .send(
            Request::post("/v1/media/images")
                .header("content-type", ct)
                .body(Body::from(body))
                .unwrap(),
        )
        .await;
    assert_eq!(res.status(), 401);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn uploads_over_15_mb_are_refused(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let mut big = jpeg(10, 10);
    big.resize(16 * 1024 * 1024, 0);
    let res = upload(&app, &farmer, "file", &big).await;
    assert_eq!(res.status(), 413);
}

async fn create_listing(app: &TestApp, token: &str, media: Value) -> Value {
    let res = app
        .authed(
            "POST",
            "/v1/listings",
            token,
            Some(
                json!({ "intent": "offer", "title": "Tomates", "wilaya_code": 9, "media_ids": media,
                         "details": { "kind": "crop", "crop_type_id": 1 } }),
            ),
        )
        .await;
    json(res).await
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn photos_attach_to_listings_in_order(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let a = json(upload(&app, &farmer, "file", &jpeg(800, 600)).await).await;
    let b = json(upload(&app, &farmer, "file", &jpeg(600, 800)).await).await;
    let l = create_listing(&app, &farmer, json!([b["id"], a["id"]])).await;
    assert_eq!(l["media"][0]["id"], b["id"]);
    assert_eq!(l["media"][1]["id"], a["id"]);
    assert_eq!(l["cover"]["id"], b["id"]);

    sqlx::query("UPDATE listings SET status = 'approved'")
        .execute(&db)
        .await
        .unwrap();
    let feed = json(app.get("/v1/listings").await).await;
    assert_eq!(feed["items"][0]["cover"]["thumb"]["width"], 240);

    // Reordering photos sends the listing back for review.
    let uri = format!("/v1/listings/{}", l["id"].as_str().unwrap());
    let res = app
        .authed(
            "PATCH",
            &uri,
            &farmer,
            Some(json!({ "media_ids": [a["id"]] })),
        )
        .await;
    let updated = json(res).await;
    assert_eq!(updated["status"], "pending");
    assert_eq!(updated["cover"]["id"], a["id"]);
    assert_eq!(updated["media"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn cannot_attach_someone_elses_photo(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let other = app.onboarded("0660000002", "farmer").await;
    let theirs = json(upload(&app, &other, "file", &jpeg(100, 100)).await).await;
    let res = create_listing(&app, &farmer, json!([theirs["id"]])).await;
    assert_eq!(res["fields"][0]["code"], "unknown_media");
    let mine = json(upload(&app, &farmer, "file", &jpeg(100, 100)).await).await;
    let res = create_listing(&app, &farmer, json!([mine["id"], mine["id"]])).await;
    assert_eq!(res["fields"][0]["code"], "duplicate");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn garbage_collection_removes_only_old_orphans(db: PgPool) {
    let (app, farmer) = setup(&db).await;
    let kept = json(upload(&app, &farmer, "file", &jpeg(300, 300)).await).await;
    let orphan = json(upload(&app, &farmer, "file", &jpeg(301, 300)).await).await;
    let fresh = json(upload(&app, &farmer, "file", &jpeg(302, 300)).await).await;
    create_listing(&app, &farmer, json!([kept["id"]])).await;
    sqlx::query("UPDATE media SET created_at = now() - interval '2 days' WHERE id <> $1::uuid")
        .bind(fresh["id"].as_str().unwrap())
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(walk(app.media_dir.path()).len(), 18);
    let removed = api::routes::media::collect_garbage(&app.state)
        .await
        .unwrap();
    assert_eq!(removed, 1);
    let ids: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM media")
        .fetch_all(&db)
        .await
        .unwrap();
    let ids: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
    assert!(ids.contains(&kept["id"].as_str().unwrap().to_owned()));
    assert!(ids.contains(&fresh["id"].as_str().unwrap().to_owned()));
    assert!(!ids.contains(&orphan["id"].as_str().unwrap().to_owned()));
    assert_eq!(walk(app.media_dir.path()).len(), 12);
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn videos_empty_without_channel(db: PgPool) {
    let app = TestApp::new(db);
    let v = json(app.get("/v1/videos").await).await;
    assert_eq!(v, json!([]));
}
