//! Idempotent reference-data seed: wilayas, communes, catalogs, first admin.

use anyhow::{Context, Result, bail};
use sqlx::PgPool;

/// The 58 wilayas (2019 division). Codes 49–58 were split from older wilayas.
const WILAYAS: [(i16, &str, &str); 58] = [
    (1, "أدرار", "Adrar"),
    (2, "الشلف", "Chlef"),
    (3, "الأغواط", "Laghouat"),
    (4, "أم البواقي", "Oum El Bouaghi"),
    (5, "باتنة", "Batna"),
    (6, "بجاية", "Béjaïa"),
    (7, "بسكرة", "Biskra"),
    (8, "بشار", "Béchar"),
    (9, "البليدة", "Blida"),
    (10, "البويرة", "Bouira"),
    (11, "تمنراست", "Tamanrasset"),
    (12, "تبسة", "Tébessa"),
    (13, "تلمسان", "Tlemcen"),
    (14, "تيارت", "Tiaret"),
    (15, "تيزي وزو", "Tizi Ouzou"),
    (16, "الجزائر", "Alger"),
    (17, "الجلفة", "Djelfa"),
    (18, "جيجل", "Jijel"),
    (19, "سطيف", "Sétif"),
    (20, "سعيدة", "Saïda"),
    (21, "سكيكدة", "Skikda"),
    (22, "سيدي بلعباس", "Sidi Bel Abbès"),
    (23, "عنابة", "Annaba"),
    (24, "قالمة", "Guelma"),
    (25, "قسنطينة", "Constantine"),
    (26, "المدية", "Médéa"),
    (27, "مستغانم", "Mostaganem"),
    (28, "المسيلة", "M'Sila"),
    (29, "معسكر", "Mascara"),
    (30, "ورقلة", "Ouargla"),
    (31, "وهران", "Oran"),
    (32, "البيض", "El Bayadh"),
    (33, "إليزي", "Illizi"),
    (34, "برج بوعريريج", "Bordj Bou Arréridj"),
    (35, "بومرداس", "Boumerdès"),
    (36, "الطارف", "El Tarf"),
    (37, "تندوف", "Tindouf"),
    (38, "تيسمسيلت", "Tissemsilt"),
    (39, "الوادي", "El Oued"),
    (40, "خنشلة", "Khenchela"),
    (41, "سوق أهراس", "Souk Ahras"),
    (42, "تيبازة", "Tipaza"),
    (43, "ميلة", "Mila"),
    (44, "عين الدفلى", "Aïn Defla"),
    (45, "النعامة", "Naâma"),
    (46, "عين تموشنت", "Aïn Témouchent"),
    (47, "غرداية", "Ghardaïa"),
    (48, "غليزان", "Relizane"),
    (49, "تيميمون", "Timimoun"),
    (50, "برج باجي مختار", "Bordj Badji Mokhtar"),
    (51, "أولاد جلال", "Ouled Djellal"),
    (52, "بني عباس", "Béni Abbès"),
    (53, "عين صالح", "In Salah"),
    (54, "عين قزام", "In Guezzam"),
    (55, "تقرت", "Touggourt"),
    (56, "جانت", "Djanet"),
    (57, "المغير", "El M'Ghair"),
    (58, "المنيعة", "El Meniaa"),
];

const CROP_TYPES: &[(&str, &str, &str, &str)] = &[
    ("tomato", "طماطم", "Tomate", "🍅"),
    ("potato", "بطاطا", "Pomme de terre", "🥔"),
    ("citrus", "حمضيات", "Agrumes", "🍊"),
    ("watermelon", "بطيخ", "Pastèque", "🍉"),
    ("pepper", "فلفل", "Poivron", "🫑"),
    ("onion", "بصل", "Oignon", "🧅"),
    ("wheat", "قمح", "Blé", "🌾"),
    ("olive", "زيتون", "Olive", "🫒"),
    ("carrot", "جزر", "Carotte", "🥕"),
    ("garlic", "ثوم", "Ail", "🧄"),
    ("eggplant", "باذنجان", "Aubergine", "🍆"),
    ("zucchini", "كوسة", "Courgette", "🥒"),
    ("cucumber", "خيار", "Concombre", "🥒"),
    ("lettuce", "خس", "Laitue", "🥬"),
    ("fig", "تين", "Figue", "🍈"),
    ("grape", "عنب", "Raisin", "🍇"),
    ("apricot", "مشمش", "Abricot", "🍑"),
    ("peach", "خوخ", "Pêche", "🍑"),
    ("apple", "تفاح", "Pomme", "🍎"),
    ("dates", "تمور", "Dattes", "🌴"),
    ("corn", "ذرة", "Maïs", "🌽"),
    ("barley", "شعير", "Orge", "🌾"),
    ("pumpkin", "قرع", "Courge", "🎃"),
    ("beans", "فاصوليا", "Haricots", "🫘"),
    ("lentils", "عدس", "Lentilles", "🫘"),
    ("chickpeas", "حمص", "Pois chiches", "🫘"),
    ("sunflower", "عباد الشمس", "Tournesol", "🌻"),
    ("strawberry", "فراولة", "Fraise", "🍓"),
];

const EQUIPMENT_TYPES: &[(&str, &str, &str, &str)] = &[
    ("irrigation", "معدات ري", "Irrigation", "💧"),
    ("tractors", "جرارات", "Tracteurs", "🚜"),
    ("greenhouse", "بيوت بلاستيكية", "Serres", "🏚️"),
    ("fertilizer", "أسمدة", "Engrais", "🪣"),
    ("seeds", "بذور", "Semences", "🌱"),
];

pub struct Commune {
    pub id: i32,
    pub wilaya_code: i16,
    pub name_ar: String,
    pub name_fr: String,
}

/// Parses the tab-separated `code \t name_ar \t name_fr` file. The first two
/// digits of the 4-digit code are the (1984-division) wilaya code.
pub fn parse_communes(text: &str) -> Result<Vec<Commune>> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate().skip(1) {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        let [code, name_ar, name_fr] = cols[..] else {
            bail!("line {}: expected 3 tab-separated columns", n + 1);
        };
        let id: i32 = code
            .parse()
            .with_context(|| format!("line {}: bad code", n + 1))?;
        out.push(Commune {
            id,
            wilaya_code: (id / 100) as i16,
            name_ar: name_ar.to_owned(),
            name_fr: title_case(name_fr),
        });
    }
    Ok(out)
}

fn title_case(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f
                    .to_uppercase()
                    .chain(c.flat_map(char::to_lowercase))
                    .collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub async fn run(pool: &PgPool, communes_text: &str, admin_phone: Option<&str>) -> Result<()> {
    let mut tx = pool.begin().await?;

    for (code, ar, fr) in WILAYAS {
        sqlx::query(
            "INSERT INTO wilayas (code, name_ar, name_fr) VALUES ($1, $2, $3)
             ON CONFLICT (code) DO UPDATE SET name_ar = EXCLUDED.name_ar, name_fr = EXCLUDED.name_fr",
        )
        .bind(code)
        .bind(ar)
        .bind(fr)
        .execute(&mut *tx)
        .await?;
    }

    for c in parse_communes(communes_text)? {
        sqlx::query(
            "INSERT INTO communes (id, wilaya_code, name_ar, name_fr) VALUES ($1, $2, $3, $4)
             ON CONFLICT (id) DO UPDATE SET name_ar = EXCLUDED.name_ar, name_fr = EXCLUDED.name_fr",
        )
        .bind(c.id)
        .bind(c.wilaya_code)
        .bind(&c.name_ar)
        .bind(&c.name_fr)
        .execute(&mut *tx)
        .await?;
    }

    for (table, rows) in [
        ("crop_types", CROP_TYPES),
        ("equipment_types", EQUIPMENT_TYPES),
    ] {
        for (sort, (key, ar, fr, emoji)) in rows.iter().enumerate() {
            sqlx::query(&format!(
                "INSERT INTO {table} (key, name_ar, name_fr, emoji, sort) VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (key) DO UPDATE SET name_ar = EXCLUDED.name_ar,
                     name_fr = EXCLUDED.name_fr, emoji = EXCLUDED.emoji, sort = EXCLUDED.sort"
            ))
            .bind(key)
            .bind(ar)
            .bind(fr)
            .bind(emoji)
            .bind(sort as i16)
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(phone) = admin_phone {
        sqlx::query(
            "INSERT INTO users (id, phone, display_name, is_admin, admin_level)
             VALUES (gen_random_uuid(), $1, 'Admin', true, 2)
             ON CONFLICT (phone) DO UPDATE SET is_admin = true, admin_level = 2",
        )
        .bind(phone)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commune_lines() {
        let text = "رقم\tاسم البلدية\tCommune - Fr\n0101\tأدرار\tADRAR\n1601\tالجزائر الوسطى\tALGER CENTRE\n";
        let c = parse_communes(text).unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].wilaya_code, 1);
        assert_eq!(c[1].id, 1601);
        assert_eq!(c[1].wilaya_code, 16);
        assert_eq!(c[1].name_fr, "Alger Centre");
    }

    #[test]
    fn real_file_parses() {
        let text = include_str!("../../../seed-data/wilayas-communes.txt");
        let c = parse_communes(text).unwrap();
        assert_eq!(c.len(), 1541);
        assert!(c.iter().all(|c| (1..=48).contains(&c.wilaya_code)));
    }
}
