use crate::db::DbResult;
use rusqlite::{params, Connection};
use std::collections::HashMap;

struct RangeSeed {
    label_en: &'static str,
    label_ar: &'static str,
    sex: &'static str, // "any" | "male" | "female"
    min_days: i32,
    max_days: i32,
    is_pregnant: bool,
    low: Option<f64>,
    high: Option<f64>,
    crit_low: Option<f64>,
    crit_high: Option<f64>,
    qual: Option<&'static str>,
}

const fn rn(
    label_en: &'static str,
    label_ar: &'static str,
    sex: &'static str,
    min_days: i32,
    max_days: i32,
    low: Option<f64>,
    high: Option<f64>,
    crit_low: Option<f64>,
    crit_high: Option<f64>,
) -> RangeSeed {
    RangeSeed {
        label_en,
        label_ar,
        sex,
        min_days,
        max_days,
        is_pregnant: false,
        low,
        high,
        crit_low,
        crit_high,
        qual: None,
    }
}

const fn rn_preg(
    label_en: &'static str,
    label_ar: &'static str,
    low: Option<f64>,
    high: Option<f64>,
    crit_low: Option<f64>,
    crit_high: Option<f64>,
) -> RangeSeed {
    RangeSeed {
        label_en,
        label_ar,
        sex: "female",
        min_days: 5475,
        max_days: 19000,
        is_pregnant: true,
        low,
        high,
        crit_low,
        crit_high,
        qual: None,
    }
}

const fn rq(normal: &'static str) -> RangeSeed {
    RangeSeed {
        label_en: "All Ages",
        label_ar: "جميع الأعمار",
        sex: "any",
        min_days: 0,
        max_days: 45000,
        is_pregnant: false,
        low: None,
        high: None,
        crit_low: None,
        crit_high: None,
        qual: Some(normal),
    }
}

struct ParamSeed {
    code: &'static str,
    name_en: &'static str,
    name_ar: &'static str,
    unit: &'static str,
    value_type: &'static str,
    standalone: bool,
    standalone_price: f64,
    formula_key: Option<&'static str>,
    high_en: &'static str,
    high_ar: &'static str,
    low_en: &'static str,
    low_ar: &'static str,
    ranges: Vec<RangeSeed>,
}

struct ProfileSeed {
    code: &'static str,
    dept_en: &'static str,
    dept_ar: &'static str,
    name_en: &'static str,
    name_ar: &'static str,
    price: f64,
    sample_en: &'static str,
    sample_ar: &'static str,
    tube: &'static str,
    prep_en: &'static str,
    prep_ar: &'static str,
    desc_en: &'static str,
    desc_ar: &'static str,
    proc_en: &'static str,
    proc_ar: &'static str,
    tat_hours: i32,
    params: Vec<ParamSeed>,
}

fn insert_profile(
    conn: &Connection,
    prof_map: &mut HashMap<String, i64>,
    param_map: &mut HashMap<String, i64>,
    p: ProfileSeed,
) -> DbResult<()> {
    conn.execute(
        "INSERT INTO test_profiles (
            code, department, department_ar, name_en, name_ar, price, is_standalone_orderable,
            sample_type_en, sample_type_ar, tube_color, prep_en, prep_ar,
            description_en, description_ar, procedure_en, procedure_ar, turnaround_hours
        ) VALUES (?1,?2,?3,?4,?5,?6,1,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
        params![
            p.code,
            p.dept_en,
            p.dept_ar,
            p.name_en,
            p.name_ar,
            p.price,
            p.sample_en,
            p.sample_ar,
            p.tube,
            p.prep_en,
            p.prep_ar,
            p.desc_en,
            p.desc_ar,
            p.proc_en,
            p.proc_ar,
            p.tat_hours
        ],
    )?;
    let prof_id = conn.last_insert_rowid();
    prof_map.insert(p.code.to_string(), prof_id);

    for (idx, tp) in p.params.into_iter().enumerate() {
        conn.execute(
            "INSERT INTO test_parameters (
                profile_id, code, name_en, name_ar, unit, value_type,
                is_standalone_orderable, standalone_price, formula_key,
                high_meaning_en, high_meaning_ar, low_meaning_en, low_meaning_ar, display_order
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![
                prof_id,
                tp.code,
                tp.name_en,
                tp.name_ar,
                tp.unit,
                tp.value_type,
                if tp.standalone { 1 } else { 0 },
                tp.standalone_price,
                tp.formula_key,
                tp.high_en,
                tp.high_ar,
                tp.low_en,
                tp.low_ar,
                idx as i32
            ],
        )?;
        let param_id = conn.last_insert_rowid();
        param_map.insert(tp.code.to_string(), param_id);

        for r in tp.ranges {
            conn.execute(
                "INSERT INTO reference_ranges (
                    parameter_id, group_label_en, group_label_ar, sex,
                    min_age_days, max_age_days, is_pregnant,
                    low_val, high_val, critical_low, critical_high, qualitative_normal
                ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    param_id,
                    r.label_en,
                    r.label_ar,
                    r.sex,
                    r.min_days,
                    r.max_days,
                    if r.is_pregnant { 1 } else { 0 },
                    r.low,
                    r.high,
                    r.crit_low,
                    r.crit_high,
                    r.qual
                ],
            )?;
        }
    }
    Ok(())
}

pub fn seed_egyptian_lab_catalog(conn: &mut Connection) -> DbResult<()> {
    let mut prof_map: HashMap<String, i64> = HashMap::new();
    let mut param_map: HashMap<String, i64> = HashMap::new();

    for p in build_profiles() {
        insert_profile(conn, &mut prof_map, &mut param_map, p)?;
    }

    // Seed 12 Egyptian Checkup Packages
    struct PkgSeed {
        code: &'static str,
        name_en: &'static str,
        name_ar: &'static str,
        desc_en: &'static str,
        desc_ar: &'static str,
        category: &'static str,
        price: f64,
        profiles: &'static [&'static str],
        params: &'static [&'static str],
    }

    let packages = vec![
        PkgSeed {
            code: "PKG_BASIC",
            name_en: "Basic Health Checkup",
            name_ar: "باقة الفحص الشامل الأساسية",
            desc_en: "Essential screening for blood count, blood sugar, liver & kidney health, cholesterol, thyroid, and urine.",
            desc_ar: "فحص دوري شامل لصورة الدم، السكر الصائم والتراكمي، وظائف الكبد والكلى، الدهون، الغدة الدرقية، وتحليل البول.",
            category: "Checkup",
            price: 1150.0,
            profiles: &["CBC", "LIPID", "URINE"],
            params: &["FBG", "HBA1C", "ALT", "AST", "CREAT", "UREA", "URIC", "TSH"],
        },
        PkgSeed {
            code: "PKG_PLATINUM",
            name_en: "Platinum Comprehensive Checkup",
            name_ar: "باقة الفحص الشامل المتقدمة (البلاتينية)",
            desc_en: "Full executive health checkup including full LFT, KFT, electrolytes, iron/ferritin, Vitamin D & B12, ESR, urine & stool.",
            desc_ar: "أشمل باقة اطمئنان طبي: صورة دم، وظائف كبد وكلى كاملة، دهون، سكر، غدة درقية، فيتامين د وب12، مخزون حديد، أملاح، سرعة ترسيب، بول وبراز.",
            category: "Checkup",
            price: 2650.0,
            profiles: &["CBC", "LFT", "KFT", "LIPID", "THYROID", "ESR", "URINE", "STOOL"],
            params: &["FBG", "HBA1C", "NA", "K", "CA_TOT", "FERR", "VIT_D", "VIT_B12"],
        },
        PkgSeed {
            code: "PKG_ANEMIA_HAIR",
            name_en: "Anemia & Hair Loss Package",
            name_ar: "باقة الأنيميا وتساقط الشعر",
            desc_en: "Targets root causes of hair fall, fatigue, and anemia: CBC, iron stores, zinc, vitamins, and thyroid.",
            desc_ar: "تحديد أسباب تساقط الشعر والأنيميا: صورة دم كاملة، مخزون الحديد، الحديد، الزنك، فيتامين د وب12، ووظائف الغدة الدرقية.",
            category: "Wellness",
            price: 1350.0,
            profiles: &["CBC", "IRON_PROF"],
            params: &["FERR", "VIT_D", "VIT_B12", "ZINC", "TSH", "FT4"],
        },
        PkgSeed {
            code: "PKG_DIABETES",
            name_en: "Diabetes Follow-Up Package",
            name_ar: "باقة متابعة مرضى السكر",
            desc_en: "Complete glycemic control and complication screening (kidney, microalbumin/ACR, and lipids).",
            desc_ar: "متابعة دقيقة لمستوى السكر التراكمي والصائم وفاطر مع فحص الدهون ووظائف الكلى والزلال الميكروسكوبي بالبول.",
            category: "Chronic Care",
            price: 980.0,
            profiles: &["LIPID", "KFT", "U_ACR_PROF"],
            params: &["FBG", "PPBG", "HBA1C", "EAG"],
        },
        PkgSeed {
            code: "PKG_INSULIN_RES",
            name_en: "Insulin Resistance & Weight Package",
            name_ar: "باقة مقاومة الأنسولين والسمنة",
            desc_en: "Evaluates HOMA-IR insulin resistance, thyroid metabolism, fatty liver enzymes, lipids, and Vitamin D.",
            desc_ar: "تقييم شامل لمقاومة الأنسولين (HOMA-IR) والغدة الدرقية وإنزيمات الكبد والدهون وفيتامين د وصورة الدم.",
            category: "Wellness",
            price: 1450.0,
            profiles: &["CBC", "LIPID"],
            params: &["FBG", "INSULIN_F", "HOMA_IR", "HBA1C", "TSH", "FT4", "ALT", "AST", "VIT_D"],
        },
        PkgSeed {
            code: "PKG_FATIGUE",
            name_en: "Fatigue & Vitamins Package",
            name_ar: "باقة الإرهاق والفيتامينات",
            desc_en: "Checks common nutritional and endocrine causes of chronic tiredness and body aches.",
            desc_ar: "الكشف عن أسباب الخمول والإرهاق المستمر وآلام العظام: فيتامين د، ب12، مخزون الحديد، الكالسيوم، المغنيسيوم، الغدة، والسكر.",
            category: "Wellness",
            price: 1490.0,
            profiles: &["CBC"],
            params: &["FERR", "VIT_D", "VIT_B12", "CA_TOT", "MG", "TSH", "FT4", "FBG", "CRP"],
        },
        PkgSeed {
            code: "PKG_PREMARITAL",
            name_en: "Pre-Marital Screening Package",
            name_ar: "باقة تحاليل ما قبل الزواج",
            desc_en: "Standard pre-marital blood group/Rh, anemia screen, blood sugar, viral hepatitis (B & C), and urine.",
            desc_ar: "فحوصات ما قبل الزواج: صورة دم، فصيلة الدم وعامل ريسوس، السكر، فيروسات الكبد B و C، وتحليل البول.",
            category: "Family",
            price: 750.0,
            profiles: &["CBC", "ABO_RH", "URINE"],
            params: &["FBG", "HBSAG", "HCV_AB"],
        },
        PkgSeed {
            code: "PKG_PREGNANCY",
            name_en: "Antenatal / Pregnancy Care Package",
            name_ar: "باقة متابعة الحمل",
            desc_en: "Essential maternal screening for anemia, Rh status, gestational glucose, thyroid, vitamins, and viral markers.",
            desc_ar: "متابعة صحة الأم والجنين: صورة دم، فصيلة وRh، سكر، غدة درقية، مخزون حديد، فيتامين د، كالسيوم، بول، وفيروسات.",
            category: "Family",
            price: 1550.0,
            profiles: &["CBC", "ABO_RH", "URINE"],
            params: &["FBG", "TSH", "FT4", "FERR", "VIT_D", "CA_TOT", "HBSAG", "HCV_AB"],
        },
        PkgSeed {
            code: "PKG_PEDIATRIC",
            name_en: "Pediatric Wellness & Growth Package",
            name_ar: "باقة فحص الأطفال والنمو",
            desc_en: "Tailored for infants and children with automatic pediatric reference intervals (anemia, calcium, Vitamin D, parasites).",
            desc_ar: "فحص شامل للأطفال (بالمعدلات الطبيعية المخصصة للأطفال): صورة دم، مخزون حديد، فيتامين د، كالسيوم، غدة، بول وبراز.",
            category: "Pediatric",
            price: 990.0,
            profiles: &["CBC", "URINE", "STOOL"],
            params: &["FERR", "VIT_D", "CA_TOT", "TSH"],
        },
        PkgSeed {
            code: "PKG_PREOP",
            name_en: "Pre-Operative Screening Package",
            name_ar: "باقة ما قبل العمليات الجراحية",
            desc_en: "Complete surgical readiness check: CBC, coagulation (PT/INR/aPTT), blood group, liver, kidney, sugar, and hepatitis.",
            desc_ar: "تحاليل تجهيز العمليات: صورة دم، سيولة الدم (PT/INR/aPTT)، فصيلة الدم، سكر، وظائف كبد وكلى، وفيروسات B و C.",
            category: "Surgical",
            price: 920.0,
            profiles: &["CBC", "COAG", "ABO_RH"],
            params: &["RBG", "ALT", "AST", "CREAT", "UREA", "HBSAG", "HCV_AB"],
        },
        PkgSeed {
            code: "PKG_CARDIAC",
            name_en: "Cardiac & Lipid Risk Package",
            name_ar: "باقة صحة القلب والدهون",
            desc_en: "Cardiovascular risk and acute cardiac marker profile with lipids, HbA1c, CRP, Troponin I, CK-MB, and electrolytes.",
            desc_ar: "تقييم صحة القلب والأوعية الدموية: صورة دهون كاملة، سكر تراكمي، CRP، إنزيمات القلب (تروبونين وCK-MB)، وأملاح الدم.",
            category: "Specialized",
            price: 1420.0,
            profiles: &["LIPID", "CARDIAC"],
            params: &["HBA1C", "CRP", "NA", "K", "CREAT", "EGFR"],
        },
        PkgSeed {
            code: "PKG_LIVER_KIDNEY",
            name_en: "Liver & Kidney Care Package",
            name_ar: "باقة الكبد والكلى الشاملة",
            desc_en: "Complete hepatic and renal function panels with urine analysis and Hepatitis B/C screening.",
            desc_ar: "فحص كامل لوظائف الكبد ووظائف الكلى وتحليل البول الكامل مع فحص فيروسات الكبد B و C.",
            category: "Specialized",
            price: 960.0,
            profiles: &["LFT", "KFT", "URINE"],
            params: &["HBSAG", "HCV_AB"],
        },
    ];

    for pkg in packages {
        conn.execute(
            "INSERT INTO test_packages (code, name_en, name_ar, description_en, description_ar, category, package_price, is_active)
             VALUES (?1,?2,?3,?4,?5,?6,?7,1)",
            params![pkg.code, pkg.name_en, pkg.name_ar, pkg.desc_en, pkg.desc_ar, pkg.category, pkg.price],
        )?;
        let pkg_id = conn.last_insert_rowid();
        for pcode in pkg.profiles {
            if let Some(&pid) = prof_map.get(*pcode) {
                conn.execute(
                    "INSERT INTO package_items (package_id, profile_id, parameter_id) VALUES (?1, ?2, NULL)",
                    params![pkg_id, pid],
                )?;
            }
        }
        for tcode in pkg.params {
            if let Some(&tid) = param_map.get(*tcode) {
                conn.execute(
                    "INSERT INTO package_items (package_id, profile_id, parameter_id) VALUES (?1, NULL, ?2)",
                    params![pkg_id, tid],
                )?;
            }
        }
    }

    Ok(())
}

fn build_profiles() -> Vec<ProfileSeed> {
    vec![
        // =====================================================================
        // 1. CBC WITH 5-PART DIFFERENTIAL
        // =====================================================================
        ProfileSeed {
            code: "CBC",
            dept_en: "Hematology",
            dept_ar: "أمراض الدم",
            name_en: "Complete Blood Count (CBC with Differential)",
            name_ar: "صورة الدم الكاملة (CBC)",
            price: 200.0,
            sample_en: "Whole Blood (EDTA)",
            sample_ar: "دم كامل (أنبوبة EDTA)",
            tube: "Purple (EDTA)",
            prep_en: "No fasting required. Avoid heavy exercise immediately before blood draw.",
            prep_ar: "لا يشترط الصيام. يفضل تجنب المجهود البدني الشديد قبل السحب مباشرة.",
            desc_en: "Evaluates red blood cells, hemoglobin, white blood cells (with 5-part differential), and platelets to screen for anemia, infections, inflammation, and bleeding/clotting disorders.",
            desc_ar: "يقيس مكونات الدم الأساسية: كرات الدم الحمراء والهيموجلوبين وكرات الدم البيضاء بأنواعها الخمسة والصفائح الدموية لتشخيص الأنيميا والالتهابات والعدوى ومشاكل التجلط.",
            proc_en: "Venipuncture into K2/K3-EDTA tube, gently inverted 8–10 times to prevent clotting, analyzed via automated hematology analyzer (electrical impedance & laser flow cytometry) with peripheral smear review if flagged.",
            proc_ar: "سحب عينة دم وريدي في أنبوبة EDTA بنفسجية مع التقليب برفق 8–10 مرات، ثم الفحص على جهاز عد الدم الآلي مع مراجعة فيلم دم ميكروسكوبي عند وجود قيم غير طبيعية.",
            tat_hours: 2,
            params: vec![
                ParamSeed {
                    code: "HGB", name_en: "Hemoglobin (Hb)", name_ar: "الهيموجلوبين", unit: "g/dL",
                    value_type: "numeric", standalone: true, standalone_price: 60.0, formula_key: None,
                    high_en: "Dehydration, polycythemia vera, smoking, chronic hypoxia, or high altitude.",
                    high_ar: "الجفاف، زيادة كرات الدم الحمراء (احمرار الدم)، التدخين، أو نقص الأكسجين المزمن.",
                    low_en: "Anemia (iron, B12, or folate deficiency), acute/chronic blood loss, hemolysis, or chronic kidney disease.",
                    low_ar: "الأنيميا (نقص الحديد أو ب12 أو الفوليك)، النزيف الحاد أو المزمن، تكسير الدم، أو أمراض الكلى المزمنة.",
                    ranges: vec![
                        rn("Newborn (0–28d)", "حديثي الولادة (0–28 يوم)", "any", 0, 28, Some(13.5), Some(22.0), Some(7.0), Some(24.0)),
                        rn("Infant (1–12m)", "رضيع (1–12 شهر)", "any", 29, 365, Some(10.5), Some(13.5), Some(7.0), Some(20.0)),
                        rn("Child (1–5y)", "طفل (1–5 سنوات)", "any", 366, 2189, Some(11.0), Some(13.5), Some(7.0), Some(20.0)),
                        rn("Child (6–11y)", "طفل (6–11 سنة)", "any", 2190, 4379, Some(11.5), Some(15.5), Some(7.0), Some(20.0)),
                        rn("Teenager Male (12–17y)", "مراهق ذكر (12–17 سنة)", "male", 4380, 6569, Some(13.0), Some(16.0), Some(7.0), Some(20.0)),
                        rn("Teenager Female (12–17y)", "مراهقة أنثى (12–17 سنة)", "female", 4380, 6569, Some(12.0), Some(16.0), Some(7.0), Some(20.0)),
                        rn("Adult Male (18+y)", "رجل بالغ (18+ سنة)", "male", 6570, 45000, Some(13.5), Some(17.5), Some(7.0), Some(20.0)),
                        rn("Adult Female (18+y)", "امرأة بالغة (18+ سنة)", "female", 6570, 45000, Some(12.0), Some(16.0), Some(7.0), Some(20.0)),
                        rn_preg("Pregnant Female", "سيدة حامل", Some(11.0), Some(14.5), Some(7.0), Some(19.0)),
                    ],
                },
                ParamSeed {
                    code: "RBC", name_en: "Red Blood Cells (RBC)", name_ar: "كرات الدم الحمراء", unit: "×10⁶/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Polycythemia, dehydration, smoking, chronic lung disease, or thalassemia trait (with low MCV).",
                    high_ar: "احمرار الدم، الجفاف، التدخين، أمراض الرئة المزمنة، أو سمة الثلاسيميا (مع انخفاض MCV).",
                    low_en: "Anemia, acute hemorrhage, bone marrow suppression, or hemolysis.",
                    low_ar: "الأنيميا، النزيف، قصور نخاع العظم، أو تكسير كرات الدم الحمراء.",
                    ranges: vec![
                        rn("Newborn (0–28d)", "حديثي الولادة", "any", 0, 28, Some(4.0), Some(6.2), None, None),
                        rn("Infant (1–12m)", "رضيع (1–12 شهر)", "any", 29, 365, Some(3.7), Some(5.2), None, None),
                        rn("Child (1–11y)", "طفل (1–11 سنة)", "any", 366, 4379, Some(4.0), Some(5.2), None, None),
                        rn("Teen/Adult Male", "ذكر (12+ سنة)", "male", 4380, 45000, Some(4.5), Some(5.9), None, None),
                        rn("Teen/Adult Female", "أنثى (12+ سنة)", "female", 4380, 45000, Some(4.0), Some(5.2), None, None),
                    ],
                },
                ParamSeed {
                    code: "HCT", name_en: "Hematocrit (PCV)", name_ar: "الهيماتوكريت", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Dehydration, polycythemia, chronic hypoxia.",
                    high_ar: "الجفاف أو زيادة لزوجة وكرات الدم الحمراء.",
                    low_en: "Anemia, hemodilution (pregnancy), or blood loss.",
                    low_ar: "الأنيميا أو النزيف أو تخفيف الدم أثناء الحمل.",
                    ranges: vec![
                        rn("Newborn (0–28d)", "حديثي الولادة", "any", 0, 28, Some(42.0), Some(65.0), Some(20.0), Some(70.0)),
                        rn("Infant (1–12m)", "رضيع", "any", 29, 365, Some(32.0), Some(42.0), Some(20.0), Some(60.0)),
                        rn("Child (1–11y)", "طفل", "any", 366, 4379, Some(34.0), Some(44.0), Some(20.0), Some(60.0)),
                        rn("Teen/Adult Male", "ذكر بالغ", "male", 4380, 45000, Some(40.0), Some(52.0), Some(20.0), Some(60.0)),
                        rn("Teen/Adult Female", "أنثى بالغة", "female", 4380, 45000, Some(36.0), Some(46.0), Some(20.0), Some(60.0)),
                    ],
                },
                ParamSeed {
                    code: "MCV", name_en: "MCV (Mean Corpuscular Volume)", name_ar: "متوسط حجم الكرة الحمراء (MCV)", unit: "fL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("MCV"),
                    high_en: "Macrocytic anemia (Vitamin B12 or folate deficiency), liver disease, hypothyroidism.",
                    high_ar: "أنيميا كبر حجم الكرات (نقص فيتامين ب12 أو حمض الفوليك)، أمراض الكبد، أو قصور الغدة الدرقية.",
                    low_en: "Microcytic anemia (iron deficiency anemia, thalassemia, anemia of chronic disease).",
                    low_ar: "أنيميا صغر حجم الكرات (أنيميا نقص الحديد أو الثلاسيميا).",
                    ranges: vec![
                        rn("Newborn (0–28d)", "حديثي الولادة", "any", 0, 28, Some(95.0), Some(115.0), None, None),
                        rn("Infant (1–12m)", "رضيع", "any", 29, 365, Some(72.0), Some(88.0), None, None),
                        rn("Child (1–11y)", "طفل", "any", 366, 4379, Some(75.0), Some(90.0), None, None),
                        rn("Teen & Adult (12+y)", "مراهق وبالغ", "any", 4380, 45000, Some(80.0), Some(100.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "MCH", name_en: "MCH (Mean Corpuscular Hb)", name_ar: "متوسط هيموجلوبين الكرة (MCH)", unit: "pg",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("MCH"),
                    high_en: "Macrocytic anemia (B12/folate deficiency).",
                    high_ar: "أنيميا نقص فيتامين ب12 أو حمض الفوليك.",
                    low_en: "Hypochromic anemia (iron deficiency or thalassemia).",
                    low_ar: "أنيميا نقص الحديد أو الثلاسيميا.",
                    ranges: vec![
                        rn("Child (1–11y)", "طفل", "any", 0, 4379, Some(24.0), Some(31.0), None, None),
                        rn("Teen & Adult (12+y)", "مراهق وبالغ", "any", 4380, 45000, Some(27.0), Some(33.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "MCHC", name_en: "MCHC", name_ar: "متوسط تركيز الهيموجلوبين (MCHC)", unit: "g/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("MCHC"),
                    high_en: "Hereditary spherocytosis, severe dehydration, or cold agglutinins.",
                    high_ar: "تكور الكرات الوراثي أو الجفاف الشديد.",
                    low_en: "Iron deficiency anemia or thalassemia.",
                    low_ar: "أنيميا نقص الحديد أو الثلاسيميا.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(32.0), Some(36.0), None, None)],
                },
                ParamSeed {
                    code: "RDW", name_en: "RDW-CV", name_ar: "تباين حجم كرات الدم (RDW)", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Anisocytosis — early iron deficiency, mixed nutritional anemia, or recent transfusion.",
                    high_ar: "تفاوت أحجام كرات الدم الحمراء (يظهر مبكراً في أنيميا نقص الحديد أو ب12).",
                    low_en: "Uniform red cell size (not clinically significant).",
                    low_ar: "تجانس حجم الكرات (لا يمثل مشكلة مرضية).",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(11.5), Some(14.5), None, None)],
                },
                ParamSeed {
                    code: "WBC", name_en: "White Blood Cells (WBC)", name_ar: "كرات الدم البيضاء", unit: "×10³/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Bacterial/viral infection, inflammation, stress, corticosteroids, or leukemia.",
                    high_ar: "عدوى بكتيرية أو فيروسية، التهاب، إجهاد، استخدام الكورتيزون، أو اضطرابات نخاع العظم.",
                    low_en: "Viral infection, bone marrow suppression, autoimmune disease, or severe sepsis.",
                    low_ar: "عدوى فيروسية، ضعف نشاط نخاع العظم، أمراض مناعية، أو بعض الأدوية.",
                    ranges: vec![
                        rn("Newborn (0–28d)", "حديثي الولادة", "any", 0, 28, Some(9.0), Some(30.0), Some(2.0), Some(35.0)),
                        rn("Infant (1–12m)", "رضيع (1–12 شهر)", "any", 29, 365, Some(6.0), Some(17.5), Some(2.0), Some(30.0)),
                        rn("Child (1–5y)", "طفل (1–5 سنوات)", "any", 366, 2189, Some(5.0), Some(15.0), Some(2.0), Some(30.0)),
                        rn("Child (6–11y)", "طفل (6–11 سنة)", "any", 2190, 4379, Some(4.5), Some(13.5), Some(2.0), Some(30.0)),
                        rn("Teen & Adult (12+y)", "مراهق وبالغ", "any", 4380, 45000, Some(4.0), Some(11.0), Some(2.0), Some(30.0)),
                    ],
                },
                ParamSeed {
                    code: "NEUT_PCT", name_en: "Neutrophils %", name_ar: "الخلايا المتعادلة %", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Acute bacterial infection, inflammation, stress, steroids.",
                    high_ar: "عدوى بكتيرية حادة، التهاب، أو استخدام الكورتيزون.",
                    low_en: "Viral infection, neutropenia, bone marrow suppression.",
                    low_ar: "عدوى فيروسية أو نقص الخلايا المتعادلة.",
                    ranges: vec![
                        rn("Infant/Child (<6y)", "رضيع/طفل (<6 سنوات)", "any", 0, 2189, Some(20.0), Some(50.0), None, None),
                        rn("Older Child & Adult (6+y)", "طفل أكبر وبالغ", "any", 2190, 45000, Some(40.0), Some(75.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "NEUT_ABS", name_en: "Absolute Neutrophils", name_ar: "العدد المطلق للمتعادلة", unit: "×10³/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("NEUT_ABS"),
                    high_en: "Neutrophilia (bacterial infection or inflammation).",
                    high_ar: "ارتفاع المتعادلة (عدوى بكتيرية أو التهاب).",
                    low_en: "Neutropenia — increased infection risk if < 1.0.",
                    low_ar: "نقص المتعادلة — يزداد خطر العدوى إذا قل عن 1.0.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(1.5), Some(7.5), Some(0.5), None)],
                },
                ParamSeed {
                    code: "LYMPH_PCT", name_en: "Lymphocytes %", name_ar: "الخلايا الليمفاوية %", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Viral infections (EBV, CMV, flu), pertussis, or lymphoproliferative disorders.",
                    high_ar: "عدوى فيروسية أو بعض اضطرابات الدم.",
                    low_en: "Acute stress, corticosteroids, immunodeficiency.",
                    low_ar: "الإجهاد الحاد أو الكورتيزون أو ضعف المناعة.",
                    ranges: vec![
                        rn("Infant/Child (<6y)", "رضيع/طفل (<6 سنوات)", "any", 0, 2189, Some(40.0), Some(70.0), None, None),
                        rn("Older Child & Adult (6+y)", "طفل أكبر وبالغ", "any", 2190, 45000, Some(20.0), Some(45.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "LYMPH_ABS", name_en: "Absolute Lymphocytes", name_ar: "العدد المطلق لليمفاوية", unit: "×10³/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("LYMPH_ABS"),
                    high_en: "Lymphocytosis (viral infection).", high_ar: "زيادة الليمفاوية (عدوى فيروسية).",
                    low_en: "Lymphopenia.", low_ar: "نقص الليمفاوية.",
                    ranges: vec![
                        rn("Infant/Child (<6y)", "رضيع/طفل", "any", 0, 2189, Some(2.0), Some(9.0), None, None),
                        rn("Older Child & Adult", "بالغ", "any", 2190, 45000, Some(1.0), Some(4.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "MONO_PCT", name_en: "Monocytes %", name_ar: "الخلايا وحيدة النواة %", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Chronic infections, recovery phase of acute infection, autoimmune conditions.",
                    high_ar: "التهابات مزمنة أو مرحلة التعافي من العدوى.",
                    low_en: "Rarely clinically significant alone.",
                    low_ar: "نادراً ما يكون له دلالة مرضية بمفرده.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(2.0), Some(10.0), None, None)],
                },
                ParamSeed {
                    code: "MONO_ABS", name_en: "Absolute Monocytes", name_ar: "العدد المطلق لوحيدة النواة", unit: "×10³/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("MONO_ABS"),
                    high_en: "Monocytosis.", high_ar: "زيادة وحيدة النواة.",
                    low_en: "Monocytopenia.", low_ar: "نقص وحيدة النواة.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.2), Some(1.0), None, None)],
                },
                ParamSeed {
                    code: "EOS_PCT", name_en: "Eosinophils %", name_ar: "الخلايا الحمضية %", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Allergies, asthma, eczema, or parasitic infections.",
                    high_ar: "الحساسية، الربو، الإكزيما، أو العدوى الطفيلية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(6.0), None, None)],
                },
                ParamSeed {
                    code: "EOS_ABS", name_en: "Absolute Eosinophils", name_ar: "العدد المطلق للحمضية", unit: "×10³/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("EOS_ABS"),
                    high_en: "Eosinophilia (allergy/parasites).", high_ar: "زيادة الحمضية (حساسية أو طفيليات).",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(0.5), None, None)],
                },
                ParamSeed {
                    code: "BASO_PCT", name_en: "Basophils %", name_ar: "الخلايا القاعدية %", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Allergic reactions or myeloproliferative conditions.",
                    high_ar: "تفاعلات حساسية أو اضطرابات نخاعية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(2.0), None, None)],
                },
                ParamSeed {
                    code: "BASO_ABS", name_en: "Absolute Basophils", name_ar: "العدد المطلق للقاعدية", unit: "×10³/µL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("BASO_ABS"),
                    high_en: "Basophilia.", high_ar: "زيادة القاعدية.", low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(0.2), None, None)],
                },
                ParamSeed {
                    code: "PLT", name_en: "Platelet Count", name_ar: "الصفائح الدموية", unit: "×10³/µL",
                    value_type: "numeric", standalone: true, standalone_price: 65.0, formula_key: None,
                    high_en: "Reactive thrombocytosis (inflammation, iron deficiency) or myeloproliferative disorder.",
                    high_ar: "زيادة الصفائح التفاعلية (الالتهاب أو نقص الحديد) أو اضطرابات نخاع العظم.",
                    low_en: "Thrombocytopenia — bleeding risk, viral infections, ITP, liver disease, or medications.",
                    low_ar: "نقص الصفائح — خطر النزيف، عدوى فيروسية، أمراض الكبد، أو تكسير مناعي للصفائح.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(150.0), Some(450.0), Some(50.0), Some(1000.0))],
                },
            ],
        },

        // =====================================================================
        // 2. ESR
        // =====================================================================
        ProfileSeed {
            code: "ESR",
            dept_en: "Hematology", dept_ar: "أمراض الدم",
            name_en: "Erythrocyte Sedimentation Rate (ESR)", name_ar: "سرعة الترسيب (ESR)",
            price: 80.0,
            sample_en: "Whole Blood (Sodium Citrate 3.8%)", sample_ar: "دم كامل (سترات الصوديوم)",
            tube: "Black (ESR)",
            prep_en: "No fasting required.", prep_ar: "لا يشترط الصيام.",
            desc_en: "Non-specific marker of systemic inflammation, autoimmune disease, or chronic infection.",
            desc_ar: "مؤشر غير نوعي للالتهابات العامة وأمراض المناعة الذاتية والعدوى المزمنة.",
            proc_en: "Westergren method measuring red cell sedimentation in mm after 1st and 2nd hours.",
            proc_ar: "طريقة ويسترجيرن لقياس معدل ترسب كرات الدم الحمراء بالمليمتر خلال الساعة الأولى والثانية.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "ESR_1H", name_en: "ESR (1st Hour)", name_ar: "سرعة الترسيب (الساعة الأولى)", unit: "mm/hr",
                    value_type: "numeric", standalone: true, standalone_price: 80.0, formula_key: None,
                    high_en: "Infection, autoimmune/rheumatic flare, anemia, pregnancy, or malignancy.",
                    high_ar: "التهابات، أمراض روماتيزمية ومناعية، أنيميا، أو حمل.",
                    low_en: "Polycythemia or sickle cell disease.", low_ar: "احمرار الدم أو الأنيميا المنجلية.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل (<12 سنة)", "any", 0, 4379, Some(0.0), Some(10.0), None, None),
                        rn("Adult Male", "رجل بالغ", "male", 4380, 45000, Some(0.0), Some(15.0), None, None),
                        rn("Adult Female", "امرأة بالغة", "female", 4380, 45000, Some(0.0), Some(20.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "ESR_2H", name_en: "ESR (2nd Hour)", name_ar: "سرعة الترسيب (الساعة الثانية)", unit: "mm/2hr",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Confirms elevated inflammatory activity.", high_ar: "يؤكد وجود نشاط التهابي مرتفع.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![
                        rn("Male", "ذكر", "male", 0, 45000, Some(0.0), Some(30.0), None, None),
                        rn("Female", "أنثى", "female", 0, 45000, Some(0.0), Some(40.0), None, None),
                    ],
                },
            ],
        },

        // =====================================================================
        // 3. COAGULATION PROFILE (PT / INR / aPTT)
        // =====================================================================
        ProfileSeed {
            code: "COAG",
            dept_en: "Hematology", dept_ar: "أمراض الدم",
            name_en: "Coagulation Profile (PT, INR, aPTT)", name_ar: "تحاليل سيولة الدم (PT / INR / aPTT)",
            price: 240.0,
            sample_en: "Citrated Plasma (3.2% Sodium Citrate)", sample_ar: "بلازما (أنبوبة زرقاء - سترات)",
            tube: "Light Blue (Citrate)",
            prep_en: "Note any anticoagulant medications (Warfarin/Marevan, Heparin). Fill tube strictly to the mark.",
            prep_ar: "يجب إبلاغ المعمل بأي أدوية سيولة (ماريفان/وارفارين). يجب ملء الأنبوبة حتى العلامة بدقة.",
            desc_en: "Assesses extrinsic (PT/INR) and intrinsic (aPTT) blood clotting pathways, liver synthetic function, and warfarin therapy.",
            desc_ar: "يقيم كفاءة تجلط الدم ومتابعة أدوية السيولة (الماريفان) وكفاءة تصنيع عوامل التجلط بالكبد وتجهيز ما قبل العمليات.",
            proc_en: "Optical or mechanical clot detection on automated coagulometer using thromboplastin (PT) and cephalin/activator (aPTT).",
            proc_ar: "قياس زمن التجلط على جهاز السيولة الآلي باستخدام كاشف الثرومبوبلاستين لحساب PT و INR و aPTT.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "PT", name_en: "Prothrombin Time (PT)", name_ar: "زمن البروثرومبين (PT)", unit: "sec",
                    value_type: "numeric", standalone: true, standalone_price: 120.0, formula_key: None,
                    high_en: "Warfarin therapy, Vitamin K deficiency, liver disease, or clotting factor deficiency.",
                    high_ar: "أدوية السيولة، نقص فيتامين ك، أمراض الكبد، أو نقص عوامل التجلط.",
                    low_en: "Hypercoagulable tendency (rarely significant).", low_ar: "نادراً ما يكون له دلالة مرضية.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(11.0), Some(13.5), None, Some(30.0))],
                },
                ParamSeed {
                    code: "INR", name_en: "INR", name_ar: "نسبة السيولة الدولية (INR)", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("INR"),
                    high_en: "Increased bleeding risk (therapeutic warfarin target is usually 2.0–3.0).",
                    high_ar: "زيادة خطر النزيف (المستهدف لمرضى الماريفان عادة 2.0–3.0 حسب توجيه الطبيب).",
                    low_en: "Sub-therapeutic anticoagulation in patients on warfarin.",
                    low_ar: "جرعة السيولة أقل من المطلوب للمرضى على أدوية السيولة.",
                    ranges: vec![rn("Normal (No Anticoagulants)", "طبيعي (بدون أدوية سيولة)", "any", 0, 45000, Some(0.8), Some(1.2), None, Some(5.0))],
                },
                ParamSeed {
                    code: "PT_CONC", name_en: "Prothrombin Activity", name_ar: "تركيز البروثرومبين", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("PT_CONC"),
                    high_en: "Normal.", high_ar: "طبيعي.",
                    low_en: "Reduced clotting activity (liver disease or anticoagulants).",
                    low_ar: "انخفاض نشاط التجلط (أدوية السيولة أو قصور الكبد).",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(70.0), Some(120.0), Some(20.0), None)],
                },
                ParamSeed {
                    code: "APTT", name_en: "aPTT", name_ar: "زمن الثرومبوبلاستين الجزئي (aPTT)", unit: "sec",
                    value_type: "numeric", standalone: true, standalone_price: 130.0, formula_key: None,
                    high_en: "Heparin therapy, hemophilia, lupus anticoagulant, or factor VIII/IX/XI deficiency.",
                    high_ar: "علاج الهيبارين، الهيموفيليا، أو نقص عوامل التجلط الداخلية.",
                    low_en: "Acute phase reaction / hypercoagulability.", low_ar: "حالة التهابية حادة أو ميل للتجلط.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(25.0), Some(38.0), None, Some(70.0))],
                },
            ],
        },

        // =====================================================================
        // 4. BLOOD GROUPING (ABO & Rh)
        // =====================================================================
        ProfileSeed {
            code: "ABO_RH",
            dept_en: "Hematology", dept_ar: "أمراض الدم",
            name_en: "Blood Grouping (ABO & Rh)", name_ar: "فصيلة الدم وعامل ريسوس (ABO & Rh)",
            price: 85.0,
            sample_en: "Whole Blood (EDTA)", sample_ar: "دم كامل (EDTA)",
            tube: "Purple (EDTA)",
            prep_en: "No special preparation.", prep_ar: "لا يشترط الصيام.",
            desc_en: "Determines ABO blood type (A, B, AB, O) and Rh(D) factor for transfusions, surgery, pre-marital, and pregnancy care.",
            desc_ar: "يحدد فصيلة الدم وعامل ريسوس (موجب/سالب) لنقل الدم والعمليات وما قبل الزواج ومتابعة الحمل.",
            proc_en: "Forward & reverse agglutination using monoclonal Anti-A, Anti-B, and Anti-D antisera.",
            proc_ar: "اختبار التلازن باستخدام أمصال Anti-A و Anti-B و Anti-D.",
            tat_hours: 1,
            params: vec![
                ParamSeed {
                    code: "ABO", name_en: "ABO Blood Group", name_ar: "فصيلة الدم (ABO)", unit: "",
                    value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "", high_ar: "", low_en: "", low_ar: "",
                    ranges: vec![rq("A|B|AB|O")],
                },
                ParamSeed {
                    code: "RH", name_en: "Rh (D) Factor", name_ar: "عامل ريسوس (Rh)", unit: "",
                    value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "", high_ar: "", low_en: "", low_ar: "",
                    ranges: vec![rq("Positive|Negative|موجب|سالب")],
                },
            ],
        },

        // =====================================================================
        // 5. LIVER FUNCTION TESTS (LFT)
        // =====================================================================
        ProfileSeed {
            code: "LFT",
            dept_en: "Clinical Chemistry", dept_ar: "الكيمياء الحيوية",
            name_en: "Liver Function Tests (LFT)", name_ar: "وظائف الكبد الكاملة",
            price: 380.0,
            sample_en: "Serum (SST Gel / Red Top)", sample_ar: "سيرم (أنبوبة صفراء/حمراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "8–12 hours fasting recommended for accurate bilirubin and proteins. Water is allowed.",
            prep_ar: "يفضل الصيام 8–12 ساعة (مسموح بشرب الماء فقط) لدقة الصفراء والبروتينات.",
            desc_en: "Evaluates liver cell integrity (ALT, AST), biliary tract flow (ALP, GGT, Bilirubin), and liver synthetic capacity (Albumin, Total Protein).",
            desc_ar: "يقيم سلامة خلايا الكبد (ALT و AST)، كفاءة القنوات المرارية (ALP و GGT والصفراء)، والقدرة التصنيعية للكبد (الألبيومين والبروتين الكلي).",
            proc_en: "Centrifuged serum analyzed by automated clinical chemistry spectrophotometer (kinetic UV & colorimetric assays).",
            proc_ar: "فصل السيرم وقياس الإنزيمات والصفراء والبروتينات على جهاز الكيمياء الآلي.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "ALT", name_en: "ALT (SGPT)", name_ar: "إنزيم الكبد (ALT / SGPT)", unit: "U/L",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: None,
                    high_en: "Fatty liver (MASLD), viral hepatitis, drug-induced liver injury, or acute hepatocellular damage.",
                    high_ar: "دهون الكبد، التهاب الكبد الفيروسي، تأثير بعض الأدوية، أو التهاب خلايا الكبد.",
                    low_en: "Normal (low values are not clinically concerning).", low_ar: "طبيعي (الانخفاض لا يمثل مشكلة).",
                    ranges: vec![
                        rn("Child (<12y)", "طفل (<12 سنة)", "any", 0, 4379, Some(5.0), Some(39.0), None, Some(500.0)),
                        rn("Teen/Adult Male", "ذكر (12+ سنة)", "male", 4380, 45000, Some(7.0), Some(45.0), None, Some(500.0)),
                        rn("Teen/Adult Female", "أنثى (12+ سنة)", "female", 4380, 45000, Some(7.0), Some(35.0), None, Some(500.0)),
                    ],
                },
                ParamSeed {
                    code: "AST", name_en: "AST (SGOT)", name_ar: "إنزيم الكبد (AST / SGOT)", unit: "U/L",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: None,
                    high_en: "Liver injury, muscle breakdown, myocardial injury, or hemolysis.",
                    high_ar: "التهاب الكبد، إجهاد أو إصابة العضلات، أو تكسير الدم.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![
                        rn("Infant (<1y)", "رضيع (<1 سنة)", "any", 0, 365, Some(15.0), Some(60.0), None, Some(500.0)),
                        rn("Child (1–11y)", "طفل (1–11 سنة)", "any", 366, 4379, Some(10.0), Some(45.0), None, Some(500.0)),
                        rn("Teen/Adult Male", "ذكر بالغ", "male", 4380, 45000, Some(8.0), Some(40.0), None, Some(500.0)),
                        rn("Teen/Adult Female", "أنثى بالغة", "female", 4380, 45000, Some(8.0), Some(35.0), None, Some(500.0)),
                    ],
                },
                ParamSeed {
                    code: "AST_ALT", name_en: "AST / ALT Ratio", name_ar: "نسبة AST / ALT", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("AST_ALT"),
                    high_en: "Ratio > 2.0 may suggest advanced fibrosis, cirrhosis, or extrahepatic (muscle) source.",
                    high_ar: "النسبة > 2.0 قد تشير لتليف متقدم أو مصدر عضلي.",
                    low_en: "Ratio < 1.0 is typical of fatty liver or acute viral hepatitis.",
                    low_ar: "النسبة < 1.0 شائعة مع دهون الكبد أو الالتهاب الكبدي الحاد.",
                    ranges: vec![rn("Adults", "البالغون", "any", 0, 45000, Some(0.5), Some(1.5), None, None)],
                },
                ParamSeed {
                    code: "ALP", name_en: "Alkaline Phosphatase (ALP)", name_ar: "الفوسفاتاز القلوي (ALP)", unit: "U/L",
                    value_type: "numeric", standalone: true, standalone_price: 95.0, formula_key: None,
                    high_en: "Biliary obstruction, bone growth (normal in children/teens!), Vitamin D deficiency, or pregnancy.",
                    high_ar: "انسداد القنوات المرارية، نمو العظام (مرتفع طبيعياً في الأطفال والمراهقين)، نقص فيتامين د، أو الحمل.",
                    low_en: "Zinc/magnesium deficiency or hypothyroidism.", low_ar: "نقص الزنك أو المغنيسيوم أو قصور الغدة الدرقية.",
                    ranges: vec![
                        rn("Child (0–11y)", "طفل (0–11 سنة)", "any", 0, 4379, Some(100.0), Some(350.0), None, None),
                        rn("Teenager (12–17y)", "مراهق (12–17 سنة)", "any", 4380, 6569, Some(75.0), Some(390.0), None, None),
                        rn("Adult (18+y)", "بالغ (18+ سنة)", "any", 6570, 45000, Some(40.0), Some(130.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "GGT", name_en: "GGT", name_ar: "إنزيم (GGT)", unit: "U/L",
                    value_type: "numeric", standalone: true, standalone_price: 110.0, formula_key: None,
                    high_en: "Cholestasis, biliary tract disease, fatty liver, or enzyme-inducing medications.",
                    high_ar: "ركود صفراوي، أمراض المرارة، دهون الكبد، أو بعض الأدوية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل", "any", 0, 4379, Some(5.0), Some(32.0), None, None),
                        rn("Adult Male", "رجل بالغ", "male", 4380, 45000, Some(8.0), Some(61.0), None, None),
                        rn("Adult Female", "امرأة بالغة", "female", 4380, 45000, Some(5.0), Some(36.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "TBIL", name_en: "Total Bilirubin", name_ar: "الصفراء الكلية", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 85.0, formula_key: None,
                    high_en: "Jaundice (>2.5), neonatal physiologic jaundice, hepatitis, hemolysis, Gilbert syndrome, or gallstones.",
                    high_ar: "الصفراء (اليرقان)، صفراء حديثي الولادة، التهاب الكبد، تكسير الدم، متلازمة جيلبرت، أو حصوات المرارة.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![
                        rn("Newborn (0–14d)", "حديثي الولادة (0–14 يوم)", "any", 0, 14, Some(0.2), Some(10.0), None, Some(15.0)),
                        rn("Infant/Child/Adult (>14d)", "أكبر من 14 يوم وبالغ", "any", 15, 45000, Some(0.1), Some(1.2), None, Some(12.0)),
                    ],
                },
                ParamSeed {
                    code: "DBIL", name_en: "Direct Bilirubin", name_ar: "الصفراء المباشرة", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 85.0, formula_key: None,
                    high_en: "Biliary obstruction, hepatitis, or cholestasis.",
                    high_ar: "انسداد القنوات المرارية أو التهاب الكبد.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(0.3), None, None)],
                },
                ParamSeed {
                    code: "IBIL", name_en: "Indirect Bilirubin", name_ar: "الصفراء غير المباشرة", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("IBIL"),
                    high_en: "Hemolysis, Gilbert syndrome, or neonatal jaundice.",
                    high_ar: "تكسير الدم، متلازمة جيلبرت، أو صفراء حديثي الولادة.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("After Newborn (>14d)", "أكبر من 14 يوم", "any", 15, 45000, Some(0.1), Some(0.9), None, None)],
                },
                ParamSeed {
                    code: "TPROT", name_en: "Total Protein", name_ar: "البروتين الكلي", unit: "g/dL",
                    value_type: "numeric", standalone: true, standalone_price: 80.0, formula_key: None,
                    high_en: "Dehydration, chronic inflammation, or hypergammaglobulinemia.",
                    high_ar: "الجفاف أو الالتهابات المزمنة.",
                    low_en: "Malnutrition, liver cirrhosis, nephrotic syndrome, or malabsorption.",
                    low_ar: "سوء التغذية، قصور الكبد، أو فقدان البروتين في البول.",
                    ranges: vec![
                        rn("Infant (<1y)", "رضيع", "any", 0, 365, Some(5.0), Some(7.5), None, None),
                        rn("Child & Adult (1+y)", "طفل وبالغ", "any", 366, 45000, Some(6.4), Some(8.3), None, None),
                    ],
                },
                ParamSeed {
                    code: "ALB", name_en: "Serum Albumin", name_ar: "الألبيومين (الزلال)", unit: "g/dL",
                    value_type: "numeric", standalone: true, standalone_price: 80.0, formula_key: None,
                    high_en: "Dehydration.", high_ar: "الجفاف.",
                    low_en: "Chronic liver disease, nephrotic syndrome, malnutrition, or systemic inflammation.",
                    low_ar: "أمراض الكبد المزمنة، المتلازمة الكلوية، سوء التغذية، أو الالتهابات الشديدة.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(3.5), Some(5.2), Some(2.0), None)],
                },
                ParamSeed {
                    code: "GLOB", name_en: "Serum Globulin", name_ar: "الجلوبيولين", unit: "g/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("GLOB"),
                    high_en: "Chronic infection, autoimmune disease, or liver disease.",
                    high_ar: "عدوى مزمنة أو أمراض مناعية أو كبدية.",
                    low_en: "Immunodeficiency or malnutrition.", low_ar: "نقص المناعة أو سوء التغذية.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(2.0), Some(3.5), None, None)],
                },
                ParamSeed {
                    code: "AG_RATIO", name_en: "A/G Ratio", name_ar: "نسبة الألبيومين/الجلوبيولين", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("AG_RATIO"),
                    high_en: "Low globulin production.", high_ar: "انخفاض الجلوبيولين.",
                    low_en: "Liver disease, kidney protein loss, or chronic inflammation.",
                    low_ar: "أمراض الكبد أو فقدان الألبيومين أو الالتهابات المزمنة.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(1.1), Some(2.5), None, None)],
                },
            ],
        },

        // =====================================================================
        // 6. KIDNEY FUNCTION TESTS (KFT)
        // =====================================================================
        ProfileSeed {
            code: "KFT",
            dept_en: "Clinical Chemistry", dept_ar: "الكيمياء الحيوية",
            name_en: "Kidney Function Tests (KFT)", name_ar: "وظائف الكلى الكاملة",
            price: 260.0,
            sample_en: "Serum (SST Gel)", sample_ar: "سيرم (أنبوبة صفراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "No strict fasting required; stay normally hydrated.",
            prep_ar: "لا يشترط الصيام؛ يفضل شرب كمية مناسبة من الماء قبل التحليل.",
            desc_en: "Evaluates renal filtration and waste clearance via Serum Creatinine, Blood Urea/BUN, Uric Acid, and auto-calculated CKD-EPI 2021 eGFR.",
            desc_ar: "يقيم كفاءة الكلى في تنقية الدم من السموم عبر الكرياتينين واليوريا وحمض اليوريك ومعدل الترشيح الكلوي (eGFR).",
            proc_en: "Enzymatic/Jaffe creatinine, urease urea, and uricase uric acid assays on automated chemistry analyzer.",
            proc_ar: "قياس الكرياتينين واليوريا وحمض اليوريك على جهاز الكيمياء الحيوية الآلي.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "CREAT", name_en: "Serum Creatinine", name_ar: "الكرياتينين بالدم", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: None,
                    high_en: "Acute or chronic kidney impairment, dehydration, urinary obstruction, or high muscle mass.",
                    high_ar: "قصور كلوي حاد أو مزمن، جفاف، انسداد المسالك البولية، أو كتلة عضلية عالية.",
                    low_en: "Low muscle mass, pregnancy, or severe malnutrition.",
                    low_ar: "انخفاض الكتلة العضلية أو الحمل.",
                    ranges: vec![
                        rn("Infant (<1y)", "رضيع (<1 سنة)", "any", 0, 365, Some(0.2), Some(0.5), None, Some(2.0)),
                        rn("Child (1–11y)", "طفل (1–11 سنة)", "any", 366, 4379, Some(0.3), Some(0.7), None, Some(3.0)),
                        rn("Teenager (12–17y)", "مراهق (12–17 سنة)", "any", 4380, 6569, Some(0.5), Some(1.0), None, Some(4.0)),
                        rn("Adult Male (18+y)", "رجل بالغ", "male", 6570, 45000, Some(0.7), Some(1.3), None, Some(5.0)),
                        rn("Adult Female (18+y)", "امرأة بالغة", "female", 6570, 45000, Some(0.6), Some(1.1), None, Some(5.0)),
                    ],
                },
                ParamSeed {
                    code: "UREA", name_en: "Blood Urea", name_ar: "البولينا (اليوريا)", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: Some("UREA"),
                    high_en: "Renal impairment, dehydration, high-protein diet, or GI bleeding.",
                    high_ar: "قصور الكلى، الجفاف، الإكثار من البروتين، أو نزيف الجهاز الهضمي.",
                    low_en: "Overhydration, low-protein diet, pregnancy, or severe liver disease.",
                    low_ar: "زيادة السوائل، قلة البروتين، الحمل، أو قصور الكبد.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل", "any", 0, 4379, Some(10.0), Some(38.0), None, Some(120.0)),
                        rn("Teen & Adult (12+y)", "مراهق وبالغ", "any", 4380, 45000, Some(15.0), Some(45.0), None, Some(150.0)),
                    ],
                },
                ParamSeed {
                    code: "BUN", name_en: "BUN (Blood Urea Nitrogen)", name_ar: "نيتروجين اليوريا (BUN)", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("BUN"),
                    high_en: "Kidney dysfunction, dehydration, high protein intake.",
                    high_ar: "قصور الكلى أو الجفاف.",
                    low_en: "Low protein intake, pregnancy, liver failure.",
                    low_ar: "قلة البروتين أو الحمل.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل", "any", 0, 4379, Some(5.0), Some(18.0), None, Some(60.0)),
                        rn("Teen & Adult (12+y)", "مراهق وبالغ", "any", 4380, 45000, Some(7.0), Some(21.0), None, Some(80.0)),
                    ],
                },
                ParamSeed {
                    code: "BUN_CREAT", name_en: "BUN / Creatinine Ratio", name_ar: "نسبة BUN / Creatinine", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("BUN_CREAT"),
                    high_en: "Pre-renal azotemia (dehydration) or GI bleeding.",
                    high_ar: "جفاف أو نقص تروية الكلى.",
                    low_en: "Low protein diet or intrinsic renal/liver disease.",
                    low_ar: "نقص البروتين أو أمراض الكبد.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(10.0), Some(20.0), None, None)],
                },
                ParamSeed {
                    code: "EGFR", name_en: "eGFR (CKD-EPI 2021)", name_ar: "معدل الترشيح الكلوي (eGFR)", unit: "mL/min/1.73m²",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("EGFR"),
                    high_en: "Normal high filtration.", high_ar: "كفاءة ترشيح طبيعية.",
                    low_en: "Reduced kidney filtration (<60 indicates CKD stage 3+ if persistent >3 months).",
                    low_ar: "انخفاض كفاءة ترشيح الكلى (أقل من 60 يستدعي متابعة طبيب الكلى).",
                    ranges: vec![rn("Adults (18+y)", "البالغون", "any", 6570, 45000, Some(90.0), None, Some(15.0), None)],
                },
                ParamSeed {
                    code: "URIC", name_en: "Uric Acid", name_ar: "حمض اليوريك (النقرس)", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: None,
                    high_en: "Gout, kidney stones, high-purine diet, renal insufficiency, or metabolic syndrome.",
                    high_ar: "النقرس، حصوات الكلى، الإكثار من اللحوم الحمراء، أو قصور الكلى.",
                    low_en: "Rarely significant (SIADH or certain medications).",
                    low_ar: "نادراً ما يمثل مشكلة مرضية.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل", "any", 0, 4379, Some(2.0), Some(5.5), None, None),
                        rn("Adult Male", "رجل بالغ", "male", 4380, 45000, Some(3.5), Some(7.2), None, Some(12.0)),
                        rn("Adult Female", "امرأة بالغة", "female", 4380, 45000, Some(2.6), Some(6.0), None, Some(12.0)),
                    ],
                },
            ],
        },

        // =====================================================================
        // 7. ELECTROLYTES & MINERALS
        // =====================================================================
        ProfileSeed {
            code: "ELEC",
            dept_en: "Clinical Chemistry", dept_ar: "الكيمياء الحيوية",
            name_en: "Electrolytes & Minerals Panel", name_ar: "أملاح ومعادن الدم",
            price: 320.0,
            sample_en: "Serum (Non-hemolyzed)", sample_ar: "سيرم (بدون تكسير)",
            tube: "Yellow (SST Gel)",
            prep_en: "Avoid prolonged tourniquet application during draw.",
            prep_ar: "لا يشترط الصيام؛ يجب تجنب ربط التورنيكيه لفترة طويلة أثناء السحب.",
            desc_en: "Measures essential body salts and minerals regulating nerve conduction, heart rhythm, hydration, and bone health.",
            desc_ar: "يقيس الأملاح والمعادن الأساسية المنظمة لضربات القلب والأعصاب والسوائل وصحة العظام.",
            proc_en: "Ion-Selective Electrode (ISE) for Na/K/Cl and spectrophotometry for Calcium, Magnesium, Phosphorus, and Zinc.",
            proc_ar: "القياس باستخدام أقطاب الأيونات الانتقائية (ISE) وجهاز الكيمياء الحيوية.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "NA", name_en: "Sodium (Na+)", name_ar: "الصوديوم (Na+)", unit: "mmol/L",
                    value_type: "numeric", standalone: true, standalone_price: 95.0, formula_key: None,
                    high_en: "Dehydration, diabetes insipidus, or excessive salt intake.",
                    high_ar: "الجفاف أو فقدان السوائل.",
                    low_en: "Hyponatremia — fluid overload, diuretics, vomiting/diarrhea, or SIADH.",
                    low_ar: "نقص الصوديوم — القيء والإسهال أو مدرات البول أو زيادة السوائل.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(136.0), Some(145.0), Some(120.0), Some(160.0))],
                },
                ParamSeed {
                    code: "K", name_en: "Potassium (K+)", name_ar: "البوتاسيوم (K+)", unit: "mmol/L",
                    value_type: "numeric", standalone: true, standalone_price: 95.0, formula_key: None,
                    high_en: "Hyperkalemia (cardiac arrhythmia risk!) — renal failure, medications, or specimen hemolysis.",
                    high_ar: "ارتفاع البوتاسيوم (خطر على ضربات القلب) — قصور الكلى أو تكسير العينة.",
                    low_en: "Hypokalemia — diuretics, vomiting/diarrhea, muscle weakness or cramps.",
                    low_ar: "نقص البوتاسيوم — القيء والإسهال أو مدرات البول ويسبب ضعف العضلات.",
                    ranges: vec![
                        rn("Infant (<1y)", "رضيع", "any", 0, 365, Some(3.7), Some(5.9), Some(2.8), Some(6.5)),
                        rn("Child & Adult (1+y)", "طفل وبالغ", "any", 366, 45000, Some(3.5), Some(5.1), Some(2.8), Some(6.2)),
                    ],
                },
                ParamSeed {
                    code: "CL", name_en: "Chloride (Cl-)", name_ar: "الكلوريد (Cl-)", unit: "mmol/L",
                    value_type: "numeric", standalone: true, standalone_price: 95.0, formula_key: None,
                    high_en: "Dehydration or metabolic acidosis.", high_ar: "الجفاف أو الحماض الأيضي.",
                    low_en: "Prolonged vomiting or metabolic alkalosis.", low_ar: "القيء المستمر أو القلاء الأيضي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(98.0), Some(107.0), Some(80.0), Some(120.0))],
                },
                ParamSeed {
                    code: "CA_TOT", name_en: "Total Calcium", name_ar: "الكالسيوم الكلي", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: None,
                    high_en: "Hyperparathyroidism, Vitamin D toxicity, or malignancy.",
                    high_ar: "فرط نشاط الغدة الجار درقية أو زيادة فيتامين د.",
                    low_en: "Vitamin D deficiency, hypoparathyroidism, CKD, or low albumin.",
                    low_ar: "نقص فيتامين د، قصور الغدة الجار درقية، أو انخفاض الألبيومين.",
                    ranges: vec![
                        rn("Child (0–11y)", "طفل", "any", 0, 4379, Some(8.8), Some(10.8), Some(6.5), Some(13.0)),
                        rn("Teen & Adult (12+y)", "مراهق وبالغ", "any", 4380, 45000, Some(8.5), Some(10.5), Some(6.5), Some(13.0)),
                    ],
                },
                ParamSeed {
                    code: "CA_CORR", name_en: "Corrected Calcium", name_ar: "الكالسيوم المصحح", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("CA_CORR"),
                    high_en: "True hypercalcemia after albumin adjustment.", high_ar: "ارتفاع حقيقي للكالسيوم بعد تصحيح الألبيومين.",
                    low_en: "True hypocalcemia.", low_ar: "نقص حقيقي للكالسيوم.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(8.5), Some(10.5), Some(6.5), Some(13.0))],
                },
                ParamSeed {
                    code: "MG", name_en: "Magnesium (Mg)", name_ar: "المغنيسيوم", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 110.0, formula_key: None,
                    high_en: "Renal insufficiency or excessive magnesium supplementation.",
                    high_ar: "قصور الكلى أو الإفراط في مكملات المغنيسيوم.",
                    low_en: "Muscle cramps, fatigue, poor intake, diuretics, or uncontrolled diabetes.",
                    low_ar: "تقلصات العضلات، الإرهاق، سوء الامتصاص، أو مدرات البول.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(1.7), Some(2.4), Some(1.0), Some(4.5))],
                },
                ParamSeed {
                    code: "ZINC", name_en: "Serum Zinc", name_ar: "الزنك بالدم", unit: "µg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 220.0, formula_key: None,
                    high_en: "Excessive zinc supplementation.", high_ar: "الإفراط في تناول مكملات الزنك.",
                    low_en: "Hair loss, poor wound healing, weakened immunity, or growth delay in children.",
                    low_ar: "تساقط الشعر، بطء التئام الجروح، ضعف المناعة، أو تأخر النمو عند الأطفال.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(60.0), Some(120.0), None, None)],
                },
            ],
        },

        // =====================================================================
        // 8. DIABETES & INSULIN RESISTANCE
        // =====================================================================
        ProfileSeed {
            code: "DIABETES",
            dept_en: "Clinical Chemistry", dept_ar: "الكيمياء الحيوية",
            name_en: "Diabetes & Insulin Resistance Profile", name_ar: "تحاليل السكر ومقاومة الأنسولين",
            price: 490.0,
            sample_en: "Fluoride Plasma / Whole Blood EDTA / Serum", sample_ar: "بلازما فلورايد / دم EDTA / سيرم",
            tube: "Grey (Fluoride) + Purple",
            prep_en: "8–10 hours fasting required for Fasting Glucose & Fasting Insulin. No fasting needed for HbA1c alone.",
            prep_ar: "يشترط الصيام 8–10 ساعات للسكر الصائم والأنسولين الصائم. السكر التراكمي لا يشترط الصيام.",
            desc_en: "Diagnoses and monitors diabetes, prediabetes, 3-month average glucose (HbA1c + eAG), and insulin resistance (HOMA-IR).",
            desc_ar: "تشخيص ومتابعة مرض السكر ومقدمات السكر ومعدل السكر خلال آخر 3 أشهر (التراكمي) ومقاومة الأنسولين (HOMA-IR).",
            proc_en: "Hexokinase glucose assay, HPLC/immunoturbidimetric HbA1c, and chemiluminescence immunoassay for insulin.",
            proc_ar: "قياس الجلوكوز الإنزيمي، والتراكمي بتقنية HPLC، والأنسولين بالمقايسة المناعية.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "FBG", name_en: "Fasting Blood Glucose", name_ar: "سكر الدم الصائم", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 65.0, formula_key: None,
                    high_en: "100–125: Prediabetes (IFG); ≥126 on two occasions: Diabetes mellitus.",
                    high_ar: "100–125: مقدمات سكر؛ ≥126 في قياسين: مرض السكري.",
                    low_en: "Hypoglycemia (<70) — insulin overdose, prolonged fasting, or endocrine disorder.",
                    low_ar: "هبوط السكر (<70) — جرعة زائدة من أدوية السكر أو صيام طويل.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(70.0), Some(99.0), Some(50.0), Some(400.0))],
                },
                ParamSeed {
                    code: "PPBG", name_en: "2-Hour Postprandial Glucose", name_ar: "سكر الدم فاطر (بعد ساعتين)", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 65.0, formula_key: None,
                    high_en: "140–199: Impaired glucose tolerance; ≥200: Diabetes mellitus.",
                    high_ar: "140–199: مرحلة ما قبل السكر؛ ≥200: مرض السكري.",
                    low_en: "Reactive hypoglycemia.", low_ar: "هبوط سكر تفاعلي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(70.0), Some(139.0), Some(50.0), Some(400.0))],
                },
                ParamSeed {
                    code: "RBG", name_en: "Random Blood Glucose", name_ar: "سكر الدم العشوائي", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 65.0, formula_key: None,
                    high_en: "≥200 with classic symptoms suggests diabetes.", high_ar: "≥200 مع أعراض السكر يشير لمرض السكري.",
                    low_en: "Hypoglycemia.", low_ar: "هبوط السكر.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(70.0), Some(140.0), Some(50.0), Some(400.0))],
                },
                ParamSeed {
                    code: "HBA1C", name_en: "HbA1c (Glycated Hemoglobin)", name_ar: "السكر التراكمي (HbA1c)", unit: "%",
                    value_type: "numeric", standalone: true, standalone_price: 220.0, formula_key: None,
                    high_en: "5.7–6.4%: Prediabetes; ≥6.5%: Diabetes; target for most diabetics is <7.0%.",
                    high_ar: "5.7–6.4%: مقدمات سكر؛ ≥6.5%: سكر؛ المستهدف لمعظم مرضى السكر أقل من 7.0%.",
                    low_en: "May appear falsely low in hemolytic anemia or recent blood loss.",
                    low_ar: "قد ينخفض ظاهرياً مع أنيميا التكسير أو النزيف الحديث.",
                    ranges: vec![rn("Normal (Non-Diabetic)", "طبيعي (غير مريض سكر)", "any", 0, 45000, Some(4.0), Some(5.6), None, Some(12.0))],
                },
                ParamSeed {
                    code: "EAG", name_en: "Estimated Avg Glucose (eAG)", name_ar: "متوسط السكر التقديري (eAG)", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("EAG"),
                    high_en: "Reflects elevated 3-month average blood glucose.", high_ar: "يعكس ارتفاع متوسط السكر خلال آخر 3 أشهر.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("Normal", "طبيعي", "any", 0, 45000, Some(70.0), Some(117.0), None, None)],
                },
                ParamSeed {
                    code: "INSULIN_F", name_en: "Fasting Insulin", name_ar: "الأنسولين الصائم", unit: "µIU/mL",
                    value_type: "numeric", standalone: true, standalone_price: 260.0, formula_key: None,
                    high_en: "Insulin resistance, metabolic syndrome, PCOS, or obesity.",
                    high_ar: "مقاومة الأنسولين، تكيس المبايض، أو السمنة.",
                    low_en: "Type 1 diabetes or pancreatic beta-cell exhaustion.",
                    low_ar: "السكري من النوع الأول أو ضعف إفراز البنكرياس.",
                    ranges: vec![rn("All Ages (Fasting)", "صائم", "any", 0, 45000, Some(2.6), Some(24.9), None, None)],
                },
                ParamSeed {
                    code: "HOMA_IR", name_en: "HOMA-IR Index", name_ar: "مؤشر مقاومة الأنسولين (HOMA-IR)", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("HOMA_IR"),
                    high_en: "≥2.5 indicates significant insulin resistance.",
                    high_ar: "≥2.5 يشير لوجود مقاومة أنسولين واضحة.",
                    low_en: "Optimal insulin sensitivity.", low_ar: "حساسية ممتازة للأنسولين.",
                    ranges: vec![rn("Optimal", "مثالي", "any", 0, 45000, Some(0.5), Some(2.49), None, None)],
                },
            ],
        },

        // =====================================================================
        // 9. LIPID PROFILE
        // =====================================================================
        ProfileSeed {
            code: "LIPID",
            dept_en: "Clinical Chemistry", dept_ar: "الكيمياء الحيوية",
            name_en: "Complete Lipid Profile", name_ar: "صورة الدهون الكاملة",
            price: 300.0,
            sample_en: "Serum (SST Gel)", sample_ar: "سيرم (أنبوبة صفراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "10–12 hours overnight fasting required (water allowed). Avoid fatty meals 24h prior.",
            prep_ar: "يشترط الصيام 10–12 ساعة (مسموح بالماء فقط) مع تجنب الوجبات الدسمة قبل التحليل بـ 24 ساعة.",
            desc_en: "Assesses cardiovascular risk by measuring Total Cholesterol, Triglycerides, HDL, auto-calculated Friedewald LDL, VLDL, Non-HDL, and risk ratios.",
            desc_ar: "يقيم مخاطر أمراض القلب والشرايين بقياس الكوليسترول الكلي والدهون الثلاثية والنافع (HDL) والضار (LDL) ونسب الخطورة.",
            proc_en: "Enzymatic colorimetric assays with automatic Friedewald calculation (automatically guarded when TG ≥ 400 mg/dL).",
            proc_ar: "القياس الإنزيمي اللوني مع الحساب التلقائي للكوليسترول الضار والـ VLDL ونسب الخطورة.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "CHOL", name_en: "Total Cholesterol", name_ar: "الكوليسترول الكلي", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 90.0, formula_key: None,
                    high_en: "200–239: Borderline high; ≥240: High cardiovascular risk.",
                    high_ar: "200–239: مرتفع حدياً؛ ≥240: مرتفع ويزيد خطر تصلب الشرايين.",
                    low_en: "Hyperthyroidism or malnutrition.", low_ar: "فرط نشاط الغدة الدرقية أو سوء التغذية.",
                    ranges: vec![
                        rn("Child/Teen (<18y)", "طفل/مراهق", "any", 0, 6569, None, Some(170.0), None, None),
                        rn("Adult Desirable", "بالغ (المعدل المثالي)", "any", 6570, 45000, None, Some(200.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "TG", name_en: "Triglycerides", name_ar: "الدهون الثلاثية", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 95.0, formula_key: None,
                    high_en: "150–199: Borderline; ≥200: High; ≥500: Acute pancreatitis risk.",
                    high_ar: "150–199: مرتفع حدياً؛ ≥200: مرتفع؛ ≥500: خطر التهاب البنكرياس الحاد.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![
                        rn("Child (<10y)", "طفل (<10 سنوات)", "any", 0, 3649, None, Some(100.0), None, Some(500.0)),
                        rn("Teen/Adult", "مراهق وبالغ", "any", 3650, 45000, None, Some(150.0), None, Some(500.0)),
                    ],
                },
                ParamSeed {
                    code: "HDL", name_en: "HDL Cholesterol (Good)", name_ar: "الكوليسترول النافع (HDL)", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 100.0, formula_key: None,
                    high_en: "Cardioprotective (≥60 is optimal).", high_ar: "مؤشر وقائي ممتاز للقلب (≥60 مثالي).",
                    low_en: "Increased cardiovascular risk (smoking, sedentary lifestyle, insulin resistance).",
                    low_ar: "يزيد خطر أمراض القلب (يرتبط بالتدخين وقلة الحركة ومقاومة الأنسولين).",
                    ranges: vec![
                        rn("Male", "ذكر", "male", 0, 45000, Some(40.0), None, None, None),
                        rn("Female", "أنثى", "female", 0, 45000, Some(50.0), None, None, None),
                    ],
                },
                ParamSeed {
                    code: "LDL", name_en: "LDL Cholesterol (Bad)", name_ar: "الكوليسترول الضار (LDL)", unit: "mg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 110.0, formula_key: Some("LDL"),
                    high_en: "Major driver of atherosclerosis; lower targets (<70 or <100) apply in diabetes/heart disease.",
                    high_ar: "المسبب الرئيسي لتصلب الشرايين (مرضى القلب والسكر يحتاجون مستويات أقل من 70–100).",
                    low_en: "Optimal.", low_ar: "مثالي.",
                    ranges: vec![
                        rn("Child/Teen", "طفل/مراهق", "any", 0, 6569, None, Some(110.0), None, None),
                        rn("Adult Optimal", "بالغ (مثالي)", "any", 6570, 45000, None, Some(130.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "VLDL", name_en: "VLDL Cholesterol", name_ar: "دهون VLDL", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("VLDL"),
                    high_en: "Elevated triglyceride-rich lipoproteins.", high_ar: "ارتفاع الدهون الثلاثية المحمولة.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(5.0), Some(30.0), None, None)],
                },
                ParamSeed {
                    code: "NON_HDL", name_en: "Non-HDL Cholesterol", name_ar: "الكوليسترول غير النافع (Non-HDL)", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("NON_HDL"),
                    high_en: "Total atherogenic cholesterol burden.", high_ar: "إجمالي الدهون المسببة لتصلب الشرايين.",
                    low_en: "Optimal.", low_ar: "مثالي.",
                    ranges: vec![rn("Adults", "البالغون", "any", 0, 45000, None, Some(130.0), None, None)],
                },
                ParamSeed {
                    code: "CHOL_HDL", name_en: "Total / HDL Risk Ratio", name_ar: "نسبة الخطورة (الكلي / النافع)", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("CHOL_HDL"),
                    high_en: "Elevated cardiac risk.", high_ar: "زيادة معامل خطورة القلب.",
                    low_en: "Low cardiac risk.", low_ar: "معامل خطورة منخفض.",
                    ranges: vec![rn("Desirable", "مثالي", "any", 0, 45000, None, Some(4.5), None, None)],
                },
                ParamSeed {
                    code: "LDL_HDL", name_en: "LDL / HDL Ratio", name_ar: "نسبة الضار / النافع", unit: "",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("LDL_HDL"),
                    high_en: "Elevated atherogenic risk.", high_ar: "زيادة خطورة تصلب الشرايين.",
                    low_en: "Optimal.", low_ar: "مثالي.",
                    ranges: vec![rn("Desirable", "مثالي", "any", 0, 45000, None, Some(3.0), None, None)],
                },
            ],
        },

        // =====================================================================
        // 10. THYROID PROFILE
        // =====================================================================
        ProfileSeed {
            code: "THYROID",
            dept_en: "Endocrinology", dept_ar: "الهرمونات والغدة الدرقية",
            name_en: "Thyroid Function Profile (TSH, FT4, FT3)", name_ar: "وظائف الغدة الدرقية الكاملة",
            price: 540.0,
            sample_en: "Serum (SST Gel)", sample_ar: "سيرم (أنبوبة صفراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "No fasting needed. If taking levothyroxine (Eltroxin), draw blood before morning dose. Avoid biotin 48h prior.",
            prep_ar: "لا يشترط الصيام. يفضل السحب قبل جرعة دواء الغدة الصباحية (إلتروكسين) وتجنب مكملات البيوتين قبلها بـ 48 ساعة.",
            desc_en: "Evaluates thyroid gland activity and pituitary feedback to diagnose hypothyroidism, hyperthyroidism, and monitor treatment.",
            desc_ar: "يقيس نشاط الغدة الدرقية لتشخيص الخمول أو النشاط الزائد ومتابعة جرعات العلاج.",
            proc_en: "Chemiluminescence immunoassay (CLIA / ECLIA) on automated hormone analyzer.",
            proc_ar: "المقايسة المناعية الكيميائية الضوئية (CLIA / ECLIA) على جهاز الهرمونات الآلي.",
            tat_hours: 4,
            params: vec![
                ParamSeed {
                    code: "TSH", name_en: "TSH", name_ar: "الهرمون المحفز للغدة (TSH)", unit: "mIU/L",
                    value_type: "numeric", standalone: true, standalone_price: 200.0, formula_key: None,
                    high_en: "Primary hypothyroidism (underactive thyroid) or inadequate levothyroxine dose.",
                    high_ar: "خمول الغدة الدرقية أو عدم كفاية جرعة العلاج.",
                    low_en: "Hyperthyroidism (overactive thyroid) or excessive thyroid medication.",
                    low_ar: "فرط نشاط الغدة الدرقية أو زيادة جرعة دواء الغدة.",
                    ranges: vec![
                        rn("Newborn (0–7d)", "حديثي الولادة (0–7 أيام)", "any", 0, 7, Some(1.0), Some(39.0), None, None),
                        rn("Infant (8d–12m)", "رضيع (أسبوع–سنة)", "any", 8, 365, Some(0.8), Some(6.2), None, None),
                        rn("Child (1–11y)", "طفل (1–11 سنة)", "any", 366, 4379, Some(0.7), Some(5.7), None, None),
                        rn("Teenager (12–17y)", "مراهق (12–17 سنة)", "any", 4380, 6569, Some(0.5), Some(4.5), None, None),
                        rn("Adult (18+y)", "بالغ (18+ سنة)", "any", 6570, 45000, Some(0.4), Some(4.2), None, None),
                        rn_preg("Pregnant (1st–3rd Tri)", "سيدة حامل", Some(0.1), Some(3.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "FT4", name_en: "Free T4 (FT4)", name_ar: "هرمون الثيروكسين الحر (Free T4)", unit: "ng/dL",
                    value_type: "numeric", standalone: true, standalone_price: 200.0, formula_key: None,
                    high_en: "Hyperthyroidism or over-replacement.", high_ar: "فرط نشاط الغدة الدرقية.",
                    low_en: "Hypothyroidism.", low_ar: "خمول الغدة الدرقية.",
                    ranges: vec![
                        rn("Newborn (0–28d)", "حديثي الولادة", "any", 0, 28, Some(1.5), Some(4.5), None, None),
                        rn("Infant (1–12m)", "رضيع", "any", 29, 365, Some(0.9), Some(2.3), None, None),
                        rn("Child/Teen (1–17y)", "طفل/مراهق", "any", 366, 6569, Some(0.8), Some(1.9), None, None),
                        rn("Adult (18+y)", "بالغ", "any", 6570, 45000, Some(0.8), Some(1.8), None, None),
                    ],
                },
                ParamSeed {
                    code: "FT3", name_en: "Free T3 (FT3)", name_ar: "هرمون الغدة الحر (Free T3)", unit: "pg/mL",
                    value_type: "numeric", standalone: true, standalone_price: 200.0, formula_key: None,
                    high_en: "Hyperthyroidism / T3 toxicosis.", high_ar: "فرط نشاط الغدة الدرقية.",
                    low_en: "Hypothyroidism or non-thyroidal illness.", low_ar: "خمول الغدة الدرقية.",
                    ranges: vec![
                        rn("Child/Teen (<18y)", "طفل/مراهق", "any", 0, 6569, Some(2.4), Some(5.0), None, None),
                        rn("Adult (18+y)", "بالغ", "any", 6570, 45000, Some(2.0), Some(4.4), None, None),
                    ],
                },
            ],
        },

        // =====================================================================
        // 11. IRON STUDIES & FERRITIN
        // =====================================================================
        ProfileSeed {
            code: "IRON_PROF",
            dept_en: "Hematology & Nutrition", dept_ar: "الحديد والفيتامينات",
            name_en: "Iron Studies Profile (Iron, TIBC, Sat%, Ferritin)", name_ar: "تحاليل الحديد ومخزون الحديد",
            price: 480.0,
            sample_en: "Serum (Morning Fasting)", sample_ar: "سيرم (صائم صباحاً)",
            tube: "Yellow (SST Gel)",
            prep_en: "Fast 8–12 hours, draw in the morning, and stop iron supplements 24–48 hours before test.",
            prep_ar: "صيام 8–12 ساعة ويفضل السحب صباحاً مع إيقاف أقراص الحديد قبل التحليل بـ 24–48 ساعة.",
            desc_en: "Comprehensive evaluation of circulating iron, iron-binding capacity (TIBC/UIBC), transferrin saturation %, and stored iron (Ferritin).",
            desc_ar: "تقييم شامل لنسبة الحديد بالدم والسعة الرابطة وتشبع الترانسفرين ومخزون الحديد بالجسم (الفيريتين).",
            proc_en: "Colorimetric assay for Iron/TIBC and CLIA immunoassay for Ferritin.",
            proc_ar: "قياس لوني للحديد وTIBC ومقايسة مناعية للفيريتين.",
            tat_hours: 4,
            params: vec![
                ParamSeed {
                    code: "IRON", name_en: "Serum Iron", name_ar: "الحديد بالدم", unit: "µg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 120.0, formula_key: None,
                    high_en: "Iron overload (hemochromatosis), iron supplements, or hemolysis.",
                    high_ar: "زيادة الحديد أو تناول مكملات حديد أو تكسير دم.",
                    low_en: "Iron deficiency anemia, chronic blood loss, or chronic inflammation.",
                    low_ar: "نقص الحديد، النزيف المزمن، أو الالتهابات المزمنة.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل", "any", 0, 4379, Some(50.0), Some(120.0), None, None),
                        rn("Adult Male", "رجل بالغ", "male", 4380, 45000, Some(65.0), Some(175.0), None, None),
                        rn("Adult Female", "امرأة بالغة", "female", 4380, 45000, Some(50.0), Some(170.0), None, None),
                    ],
                },
                ParamSeed {
                    code: "TIBC", name_en: "TIBC", name_ar: "السعة الرابطة الكلية للحديد (TIBC)", unit: "µg/dL",
                    value_type: "numeric", standalone: true, standalone_price: 120.0, formula_key: None,
                    high_en: "Iron deficiency anemia or pregnancy.", high_ar: "أنيميا نقص الحديد أو الحمل.",
                    low_en: "Anemia of chronic disease, iron overload, or liver disease.",
                    low_ar: "أنيميا الأمراض المزمنة أو زيادة الحديد أو أمراض الكبد.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(250.0), Some(450.0), None, None)],
                },
                ParamSeed {
                    code: "UIBC", name_en: "UIBC", name_ar: "السعة الرابطة غير المشبعة (UIBC)", unit: "µg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("UIBC"),
                    high_en: "Iron deficiency.", high_ar: "نقص الحديد.",
                    low_en: "Iron overload or chronic inflammation.", low_ar: "زيادة الحديد أو التهاب مزمن.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(110.0), Some(370.0), None, None)],
                },
                ParamSeed {
                    code: "TSAT", name_en: "Transferrin Saturation", name_ar: "نسبة تشبع الحديد", unit: "%",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("TSAT"),
                    high_en: ">45% suggests iron overload / hemochromatosis.", high_ar: ">45% يشير لزيادة ترسب الحديد.",
                    low_en: "<20% indicates iron deficiency.", low_ar: "<20% يشير لنقص الحديد.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(20.0), Some(45.0), None, None)],
                },
                ParamSeed {
                    code: "FERR", name_en: "Serum Ferritin", name_ar: "مخزون الحديد (الفيريتين)", unit: "ng/mL",
                    value_type: "numeric", standalone: true, standalone_price: 260.0, formula_key: None,
                    high_en: "Acute/chronic inflammation (acute phase reactant), fatty liver, or iron overload.",
                    high_ar: "التهابات حادة أو مزمنة، دهون الكبد، أو زيادة مخزون الحديد.",
                    low_en: "Depleted iron stores — earliest & most specific marker of iron deficiency (causes hair loss & fatigue).",
                    low_ar: "نقص مخزون الحديد — أدق مؤشر مبكر لأنيميا نقص الحديد وتساقط الشعر والإرهاق.",
                    ranges: vec![
                        rn("Child (<12y)", "طفل", "any", 0, 4379, Some(15.0), Some(140.0), None, None),
                        rn("Teen/Adult Male", "ذكر بالغ", "male", 4380, 45000, Some(24.0), Some(336.0), None, None),
                        rn("Teen/Adult Female", "أنثى بالغة", "female", 4380, 45000, Some(15.0), Some(200.0), None, None),
                    ],
                },
            ],
        },

        // =====================================================================
        // 12. VITAMINS (VITAMIN D & B12)
        // =====================================================================
        ProfileSeed {
            code: "VITAMINS",
            dept_en: "Hematology & Nutrition", dept_ar: "الحديد والفيتامينات",
            name_en: "Vitamins Panel (Vitamin D & B12)", name_ar: "باقة الفيتامينات (فيتامين د و ب12)",
            price: 680.0,
            sample_en: "Serum (SST Gel)", sample_ar: "سيرم (أنبوبة صفراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "No fasting required; pause vitamin supplements for 24–48 hours if possible.",
            prep_ar: "لا يشترط الصيام؛ يفضل إيقاف مكملات الفيتامينات قبل التحليل بـ 24–48 ساعة.",
            desc_en: "Measures 25-Hydroxy Vitamin D (bone health, immunity, energy) and Vitamin B12 (nerves, red blood cell production).",
            desc_ar: "يقيس فيتامين د (للعظام والمناعة والطاقة) وفيتامين ب12 (للأعصاب وتكوين الدم والذاكرة).",
            proc_en: "Chemiluminescence immunoassay (CLIA / ECLIA).",
            proc_ar: "المقايسة المناعية الكيميائية الضوئية (CLIA / ECLIA).",
            tat_hours: 6,
            params: vec![
                ParamSeed {
                    code: "VIT_D", name_en: "Vitamin D (25-OH)", name_ar: "فيتامين د (25-OH)", unit: "ng/mL",
                    value_type: "numeric", standalone: true, standalone_price: 420.0, formula_key: None,
                    high_en: ">100 ng/mL risks hypercalcemia / Vitamin D toxicity.",
                    high_ar: ">100 قد يسبب سمية فيتامين د وارتفاع الكالسيوم.",
                    low_en: "<20: Deficient; 20–29: Insufficient — bone pain, fatigue, hair loss, muscle weakness.",
                    low_ar: "<20: نقص شديد؛ 20–29: عدم كفاية — يسبب آلام العظام والإرهاق وتساقط الشعر.",
                    ranges: vec![rn("All Ages (Sufficient)", "جميع الأعمار (كافٍ)", "any", 0, 45000, Some(30.0), Some(100.0), None, Some(150.0))],
                },
                ParamSeed {
                    code: "VIT_B12", name_en: "Vitamin B12", name_ar: "فيتامين ب12", unit: "pg/mL",
                    value_type: "numeric", standalone: true, standalone_price: 300.0, formula_key: None,
                    high_en: "Recent B12 injections/supplements or liver conditions.",
                    high_ar: "حقن أو مكملات ب12 الحديثة.",
                    low_en: "Tingling/numbness in hands & feet, fatigue, memory fog, macrocytic anemia.",
                    low_ar: "تنميل الأطراف، الإرهاق، ضعف التركيز، وأنيميا نقص ب12.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(200.0), Some(900.0), None, None)],
                },
            ],
        },

        // =====================================================================
        // 13. INFLAMMATION & RHEUMATOLOGY (CRP, ASO, RF)
        // =====================================================================
        ProfileSeed {
            code: "INFLAM",
            dept_en: "Immunology & Serology", dept_ar: "المناعة والالتهابات",
            name_en: "Inflammation & Rheumatic Markers (CRP, ASO, RF)", name_ar: "دلالات الالتهاب والروماتيزم",
            price: 360.0,
            sample_en: "Serum (SST Gel)", sample_ar: "سيرم (أنبوبة صفراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "No fasting required.", prep_ar: "لا يشترط الصيام.",
            desc_en: "Quantitative markers of acute inflammation (CRP), streptococcal infection (ASO), and rheumatoid arthritis (RF).",
            desc_ar: "يقيس بروتين الالتهاب التفاعلي (CRP)، وميكروب اللوز السبحي (ASO)، ومعامل الروماتويد (RF).",
            proc_en: "Quantitative immunoturbidimetry / latex agglutination.",
            proc_ar: "القياس الكمي بالترسيب المناعي العكري.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "CRP", name_en: "CRP (Quantitative)", name_ar: "البروتين التفاعلي (CRP)", unit: "mg/L",
                    value_type: "numeric", standalone: true, standalone_price: 130.0, formula_key: None,
                    high_en: "Acute bacterial infection, tissue injury, autoimmune flare, or systemic inflammation.",
                    high_ar: "عدوى بكتيرية حادة، التهاب نشط، أو نشاط أمراض مناعية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, None, Some(5.0), None, Some(100.0))],
                },
                ParamSeed {
                    code: "ASO", name_en: "ASO Titer", name_ar: "ميكروب السبحي (ASO)", unit: "IU/mL",
                    value_type: "numeric", standalone: true, standalone_price: 120.0, formula_key: None,
                    high_en: "Recent Group A Streptococcal throat/skin infection or post-streptococcal rheumatic fever.",
                    high_ar: "عدوى حديثة بالميكروب السبحي باللوزتين أو حمى روماتيزمية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, None, Some(200.0), None, None)],
                },
                ParamSeed {
                    code: "RF", name_en: "Rheumatoid Factor (RF)", name_ar: "معامل الروماتويد (RF)", unit: "IU/mL",
                    value_type: "numeric", standalone: true, standalone_price: 130.0, formula_key: None,
                    high_en: "Rheumatoid arthritis, Sjögren syndrome, or chronic infections.",
                    high_ar: "التهاب المفاصل الروماتويدي أو بعض الأمراض المناعية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, None, Some(14.0), None, None)],
                },
            ],
        },

        // =====================================================================
        // 14. CARDIAC MARKERS
        // =====================================================================
        ProfileSeed {
            code: "CARDIAC",
            dept_en: "Clinical Chemistry", dept_ar: "إنزيمات القلب",
            name_en: "Cardiac Markers (Troponin I, CK-MB)", name_ar: "إنزيمات القلب (تروبونين و CK-MB)",
            price: 450.0,
            sample_en: "Serum / Heparin Plasma", sample_ar: "سيرم / بلازما هيبارين",
            tube: "Yellow (SST Gel)",
            prep_en: "STAT emergency test — no fasting required.", prep_ar: "تحليل طوارئ سريع — لا يشترط الصيام.",
            desc_en: "Detects acute myocardial injury (heart attack) rapidly via cardiac Troponin I and CK-MB.",
            desc_ar: "يكشف عن إصابة عضلة القلب الحادة بسرعة ودقة عبر التروبونين و CK-MB.",
            proc_en: "High-sensitivity cardiac Troponin I immunoassay and CK-MB immunoinhibition/mass assay.",
            proc_ar: "مقايسة مناعية عالية الحساسية للتروبونين و CK-MB.",
            tat_hours: 1,
            params: vec![
                ParamSeed {
                    code: "TROP_I", name_en: "Troponin I (hs-cTnI)", name_ar: "تروبونين القلب (Troponin I)", unit: "ng/mL",
                    value_type: "numeric", standalone: true, standalone_price: 280.0, formula_key: None,
                    high_en: "CRITICAL: Acute myocardial infarction, myocarditis, or severe cardiac strain.",
                    high_ar: "حرج: جلطة أو إصابة حادة في عضلة القلب أو التهاب عضلة القلب.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, None, Some(0.04), None, Some(0.10))],
                },
                ParamSeed {
                    code: "CK_MB", name_en: "CK-MB", name_ar: "إنزيم القلب (CK-MB)", unit: "U/L",
                    value_type: "numeric", standalone: true, standalone_price: 190.0, formula_key: None,
                    high_en: "Myocardial injury or severe skeletal muscle damage.",
                    high_ar: "إصابة عضلة القلب أو إجهاد عضلي شديد.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, None, Some(25.0), None, Some(50.0))],
                },
            ],
        },

        // =====================================================================
        // 15. VIROLOGY & SEROLOGY
        // =====================================================================
        ProfileSeed {
            code: "VIROLOGY",
            dept_en: "Virology & Serology", dept_ar: "الفيروسات والمناعة",
            name_en: "Hepatitis & H. Pylori Screening", name_ar: "فيروسات الكبد وجرثومة المعدة",
            price: 420.0,
            sample_en: "Serum / Stool (for H. pylori Ag)", sample_ar: "سيرم / عينة براز (لجرثومة المعدة)",
            tube: "Yellow (SST Gel)",
            prep_en: "For H. pylori Stool Ag: stop PPIs (antacids) 2 weeks and antibiotics 4 weeks prior if possible.",
            prep_ar: "لتحليل جرثومة المعدة بالبراز: يفضل إيقاف أدوية الحموضة قبلها بأسبوعين والمضادات الحيوية بـ 4 أسابيع.",
            desc_en: "Screens for Hepatitis B surface antigen (HBsAg), Hepatitis C antibodies (HCV Ab), and active H. pylori infection.",
            desc_ar: "الكشف عن فيروس الكبد B وفيروس الكبد C وجرثومة المعدة النشطة.",
            proc_en: "ELISA / CLIA immunoassay (HBsAg, HCV Ab) and monoclonal stool antigen assay (H. pylori).",
            proc_ar: "تقنية ELISA / CLIA للفيروسات واختبار الأنتيجين المونكلونال لجرثومة المعدة.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "HBSAG", name_en: "HBsAg (Hepatitis B)", name_ar: "فيروس الكبد B (HBsAg)", unit: "",
                    value_type: "qualitative", standalone: true, standalone_price: 150.0, formula_key: None,
                    high_en: "Reactive — indicates active Hepatitis B infection; confirm with HBV DNA PCR.",
                    high_ar: "إيجابي — يشير لعدوى بفيروس B ويستدعي تأكيد بـ PCR.",
                    low_en: "Non-Reactive (Normal).", low_ar: "سلبي (طبيعي).",
                    ranges: vec![rq("Non-Reactive|Negative|سلبي|غير متفاعل")],
                },
                ParamSeed {
                    code: "HCV_AB", name_en: "HCV Antibodies (Hepatitis C)", name_ar: "الأجسام المضادة لفيروس C", unit: "",
                    value_type: "qualitative", standalone: true, standalone_price: 150.0, formula_key: None,
                    high_en: "Reactive — indicates past or current HCV exposure; confirm active infection with HCV RNA PCR.",
                    high_ar: "إيجابي — يشير لتعرض سابق أو حالي لفيروس C ويُؤكد بـ PCR.",
                    low_en: "Non-Reactive (Normal).", low_ar: "سلبي (طبيعي).",
                    ranges: vec![rq("Non-Reactive|Negative|سلبي|غير متفاعل")],
                },
                ParamSeed {
                    code: "HPYLORI", name_en: "H. pylori Stool Antigen", name_ar: "جرثومة المعدة في البراز", unit: "",
                    value_type: "qualitative", standalone: true, standalone_price: 180.0, formula_key: None,
                    high_en: "Positive — active Helicobacter pylori stomach infection.",
                    high_ar: "إيجابي — وجود عدوى نشطة بجرثومة المعدة.",
                    low_en: "Negative (Normal).", low_ar: "سلبي (طبيعي).",
                    ranges: vec![rq("Negative|سلبي")],
                },
            ],
        },

        // =====================================================================
        // 16. FERTILITY & PREGNANCY HORMONES
        // =====================================================================
        ProfileSeed {
            code: "HORMONES",
            dept_en: "Endocrinology", dept_ar: "الهرمونات والخصوبة",
            name_en: "Reproductive Hormones (β-hCG, Prolactin, LH, FSH, Testosterone)", name_ar: "هرمونات الخصوبة والحمل",
            price: 850.0,
            sample_en: "Serum (SST Gel)", sample_ar: "سيرم (أنبوبة صفراء)",
            tube: "Yellow (SST Gel)",
            prep_en: "For LH/FSH: usually Day 2–3 of menstrual cycle. For Prolactin: morning draw after 2–3h awake, rest 20 min.",
            prep_ar: "لتحاليل LH و FSH: غالباً اليوم الثاني أو الثالث للدورة. للبرولاكتين: سحب صباحي مع الراحة 20 دقيقة قبل السحب.",
            desc_en: "Quantitative pregnancy hormone (β-hCG) and reproductive fertility hormones for both women and men.",
            desc_ar: "هرمون الحمل الرقمي وهرمونات الخصوبة والذكورة واللبن للرجال والسيدات.",
            proc_en: "Automated chemiluminescence immunoassay (CLIA / ECLIA).",
            proc_ar: "المقايسة المناعية الكيميائية الضوئية (CLIA / ECLIA).",
            tat_hours: 4,
            params: vec![
                ParamSeed {
                    code: "BHCG", name_en: "Quantitative β-hCG", name_ar: "هرمون الحمل الرقمي (β-hCG)", unit: "mIU/mL",
                    value_type: "numeric", standalone: true, standalone_price: 220.0, formula_key: None,
                    high_en: ">25 mIU/mL confirms pregnancy; doubles every ~48h in early healthy pregnancy.",
                    high_ar: ">25 يؤكد الحمل ويتضاعف كل 48 ساعة في بداية الحمل الطبيعي.",
                    low_en: "<5 mIU/mL: Non-pregnant.", low_ar: "<5: لا يوجد حمل.",
                    ranges: vec![rn("Non-Pregnant", "غير حامل", "any", 0, 45000, None, Some(5.0), None, None)],
                },
                ParamSeed {
                    code: "PRL", name_en: "Prolactin", name_ar: "هرمون اللبن (البرولاكتين)", unit: "ng/mL",
                    value_type: "numeric", standalone: true, standalone_price: 210.0, formula_key: None,
                    high_en: "Pregnancy, stress, medications, hypothyroidism, or pituitary prolactinoma.",
                    high_ar: "الحمل، التوتر، بعض الأدوية، خمول الغدة، أو زيادة إفراز الغدة النخامية.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![
                        rn("Adult Male", "رجل بالغ", "male", 4380, 45000, Some(4.0), Some(15.2), None, None),
                        rn("Non-Pregnant Female", "أنثى (غير حامل)", "female", 4380, 45000, Some(4.8), Some(23.3), None, None),
                    ],
                },
                ParamSeed {
                    code: "TESTO", name_en: "Total Testosterone", name_ar: "هرمون الذكورة الكلي (Testosterone)", unit: "ng/dL",
                    value_type: "numeric", standalone: true, standalone_price: 250.0, formula_key: None,
                    high_en: "In women: PCOS or hyperandrogenism; in men: exogenous supplementation.",
                    high_ar: "في السيدات: تكيس المبايض؛ في الرجال: المكملات الهرمونية.",
                    low_en: "In men: hypogonadism, fatigue, reduced muscle mass.",
                    low_ar: "في الرجال: قصور الغدد التناسلية والإرهاق.",
                    ranges: vec![
                        rn("Adult Male", "رجل بالغ", "male", 6570, 45000, Some(264.0), Some(916.0), None, None),
                        rn("Adult Female", "امرأة بالغة", "female", 6570, 45000, Some(15.0), Some(70.0), None, None),
                    ],
                },
            ],
        },

        // =====================================================================
        // 17. URINE MICROALBUMIN / ACR
        // =====================================================================
        ProfileSeed {
            code: "U_ACR_PROF",
            dept_en: "Clinical Chemistry", dept_ar: "وظائف الكلى",
            name_en: "Urine Microalbumin / Creatinine Ratio (ACR)", name_ar: "الزلال الميكروسكوبي بالبول (ACR)",
            price: 240.0,
            sample_en: "Random / First-Morning Urine", sample_ar: "عينة بول صباحية",
            tube: "Urine Cup",
            prep_en: "First-morning midstream urine preferred. Avoid strenuous exercise 24h before.",
            prep_ar: "يفضل أول عينة بول صباحية مع تجنب المجهود الشديد قبلها بـ 24 ساعة.",
            desc_en: "Earliest sensitive test to detect diabetic or hypertensive kidney damage before standard urine dipstick turns positive.",
            desc_ar: "أدق تحليل مبكر لاكتشاف تأثير السكر أو الضغط على الكلى قبل ظهور الزلال في تحليل البول العادي.",
            proc_en: "Immunoturbidimetric urine microalbumin + enzymatic urine creatinine with auto-computed mg/g ACR.",
            proc_ar: "قياس الزلال الميكروسكوبي والكرياتينين في البول مع الحساب التلقائي لنسبة ACR.",
            tat_hours: 3,
            params: vec![
                ParamSeed {
                    code: "U_MALB", name_en: "Urine Microalbumin", name_ar: "الزلال الميكروسكوبي", unit: "mg/L",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Early glomerular leakage.", high_ar: "تسرب مبكر للزلال من الكلى.",
                    low_en: "Normal.", low_ar: "طبيعي.",
                    ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, None, Some(20.0), None, None)],
                },
                ParamSeed {
                    code: "U_CREAT", name_en: "Urine Creatinine", name_ar: "كرياتينين البول", unit: "mg/dL",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None,
                    high_en: "Concentrated urine.", high_ar: "بول مركز.", low_en: "Dilute urine.", low_ar: "بول مخفف.",
                    ranges: vec![rn("Random Urine", "عينة بول عشوائية", "any", 0, 45000, Some(20.0), Some(300.0), None, None)],
                },
                ParamSeed {
                    code: "U_ACR", name_en: "Albumin / Creatinine Ratio (ACR)", name_ar: "نسبة الزلال للكرياتينين (ACR)", unit: "mg/g",
                    value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: Some("U_ACR"),
                    high_en: "30–300: Microalbuminuria (early diabetic nephropathy); >300: Macroalbuminuria.",
                    high_ar: "30–300: زلال ميكروسكوبي (تأثر مبكر للكلى)؛ >300: زلال واضح.",
                    low_en: "Normal (<30 mg/g).", low_ar: "طبيعي (<30).",
                    ranges: vec![rn("Normal", "طبيعي", "any", 0, 45000, None, Some(30.0), None, Some(300.0))],
                },
            ],
        },

        // =====================================================================
        // 18. COMPLETE URINE ANALYSIS
        // =====================================================================
        ProfileSeed {
            code: "URINE",
            dept_en: "Clinical Microscopy", dept_ar: "الميكروسكوب والطفيليات",
            name_en: "Complete Urine Analysis", name_ar: "تحليل البول الكامل",
            price: 110.0,
            sample_en: "Midstream Urine (Sterile Cup)", sample_ar: "عينة بول (كوب معقم)",
            tube: "Urine Cup",
            prep_en: "Collect midstream clean-catch urine; deliver to lab within 1 hour.",
            prep_ar: "تجميع منتصف تيار البول في كوب معقم وتسليمه للمعمل خلال ساعة.",
            desc_en: "Physical, chemical (dipstick), and microscopic examination of urine for UTIs, crystals/stones, kidney disease, and glycosuria.",
            desc_ar: "فحص فيزيائي وكيميائي وميكروسكوبي للبول لاكتشاف الصديد والأملاح والحصوات والزلال والسكر في البول.",
            proc_en: "Visual inspection, 10-parameter reagent strip chemistry, and 400× microscopic sediment examination.",
            proc_ar: "فحص ظاهري وشريط كيميائي وفحص الراسب تحت الميكروسكوب.",
            tat_hours: 2,
            params: vec![
                ParamSeed { code: "U_COLOR", name_en: "Color", name_ar: "اللون", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Dark/Red suggests dehydration, bilirubin, or hematuria.", high_ar: "اللون الداكن أو الأحمر قد يشير لجفاف أو صفراء أو دم.", low_en: "", low_ar: "", ranges: vec![rq("Yellow|Pale Yellow|Amber Yellow|أصفر|أصفر فاتح")] },
                ParamSeed { code: "U_ASPECT", name_en: "Aspect / Clarity", name_ar: "العكارة", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Turbidity suggests pus cells, crystals, or bacteria.", high_ar: "العكارة قد تشير لوجود صديد أو أملاح أو بكتيريا.", low_en: "", low_ar: "", ranges: vec![rq("Clear|رائق")] },
                ParamSeed { code: "U_SG", name_en: "Specific Gravity", name_ar: "الكثافة النوعية", unit: "", value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Concentrated urine / dehydration.", high_ar: "تركيز البول أو الجفاف.", low_en: "Dilute urine.", low_ar: "بول مخفف.", ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(1.005), Some(1.030), None, None)] },
                ParamSeed { code: "U_PH", name_en: "Urine pH", name_ar: "الأس الهيدروجيني (pH)", unit: "", value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Alkaline urine (certain UTIs or diet).", high_ar: "بول قلوي.", low_en: "Acidic urine (uric acid stone risk).", low_ar: "بول حمضي.", ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(5.0), Some(7.5), None, None)] },
                ParamSeed { code: "U_ALB", name_en: "Albumin (Protein)", name_ar: "الزلال", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Proteinuria — kidney disease, UTI, or preeclampsia in pregnancy.", high_ar: "وجود زلال — التهاب أو تأثر الكلى أو تسمم حمل.", low_en: "", low_ar: "", ranges: vec![rq("Nil|Negative|لا يوجد|سلبي")] },
                ParamSeed { code: "U_GLU", name_en: "Glucose", name_ar: "السكر بالبول", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Elevated blood sugar (>180 mg/dL) or SGLT2 medications.", high_ar: "ارتفاع السكر بالدم.", low_en: "", low_ar: "", ranges: vec![rq("Nil|Negative|لا يوجد|سلبي")] },
                ParamSeed { code: "U_KET", name_en: "Ketones (Acetone)", name_ar: "الأسيتون", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "DKA, prolonged fasting, vomiting, or low-carb diet.", high_ar: "حماض كيتوني سكري أو قيء شديد أو صيام طويل.", low_en: "", low_ar: "", ranges: vec![rq("Nil|Negative|لا يوجد|سلبي")] },
                ParamSeed { code: "U_PUS", name_en: "Pus Cells (WBCs)", name_ar: "خلايا الصديد", unit: "/HPF", value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Urinary tract infection (UTI) or kidney inflammation.", high_ar: "التهاب المسالك البولية أو الكلى.", low_en: "", low_ar: "", ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(5.0), None, None)] },
                ParamSeed { code: "U_RBC", name_en: "Red Blood Cells", name_ar: "كرات الدم الحمراء", unit: "/HPF", value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Kidney stones, UTI, glomerular disease, or menstruation.", high_ar: "حصوات، التهاب، أو دم في البول.", low_en: "", low_ar: "", ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(3.0), None, None)] },
                ParamSeed { code: "U_CRYS", name_en: "Crystals / Salts", name_ar: "الأملاح والكريستالات", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Calcium oxalate / uric acid / amorphous urates — stone risk if heavy.", high_ar: "أملاح أوكسالات أو يورات — قد تسبب حصوات عند زيادتها.", low_en: "", low_ar: "", ranges: vec![rq("Nil|None|Few|لا يوجد")] },
            ],
        },

        // =====================================================================
        // 19. COMPLETE STOOL ANALYSIS
        // =====================================================================
        ProfileSeed {
            code: "STOOL",
            dept_en: "Clinical Microscopy", dept_ar: "الميكروسكوب والطفيليات",
            name_en: "Complete Stool Analysis", name_ar: "تحليل البراز الكامل",
            price: 110.0,
            sample_en: "Fresh Stool Sample", sample_ar: "عينة براز حديثة",
            tube: "Stool Cup",
            prep_en: "Deliver fresh sample within 1 hour; avoid contamination with urine.",
            prep_ar: "تسليم عينة حديثة خلال ساعة مع عدم اختلاطها بالبول.",
            desc_en: "Screens for intestinal parasites, ova, cysts (Entamoeba, Giardia), undigested food, pus, blood, and GI infections.",
            desc_ar: "فحص شامل للكشف عن الطفيليات والديدان (الأميبا، الجيارديا)، الصديد، الدم، وعسر الهضم.",
            proc_en: "Macroscopic inspection plus wet-mount saline & iodine microscopy at 100× and 400×.",
            proc_ar: "فحص ظاهري وفحص ميكروسكوبي بالمحلول الملحي واليود.",
            tat_hours: 2,
            params: vec![
                ParamSeed { code: "S_CONS", name_en: "Consistency", name_ar: "القوام", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Loose/watery indicates diarrhea/gastroenteritis.", high_ar: "قوام سائل يشير لإسهال أو نزلة معوية.", low_en: "", low_ar: "", ranges: vec![rq("Formed|Soft|متماسك|لين")] },
                ParamSeed { code: "S_MUC", name_en: "Mucus", name_ar: "المخاط", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Colitis, IBS, or parasitic/bacterial infection.", high_ar: "التهاب القولون أو عدوى معوية.", low_en: "", low_ar: "", ranges: vec![rq("Nil|Absent|لا يوجد")] },
                ParamSeed { code: "S_PUS", name_en: "Pus Cells", name_ar: "خلايا الصديد", unit: "/HPF", value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Bacterial dysentery or inflammatory bowel flare.", high_ar: "عدوى بكتيرية أو التهاب بالأمعاء.", low_en: "", low_ar: "", ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(3.0), None, None)] },
                ParamSeed { code: "S_RBC", name_en: "Red Blood Cells", name_ar: "كرات الدم الحمراء", unit: "/HPF", value_type: "numeric", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Amebic/bacterial dysentery, fissures, or GI bleeding.", high_ar: "دوسنتاريا أو نزيف بالجهاز الهضمي.", low_en: "", low_ar: "", ranges: vec![rn("All Ages", "جميع الأعمار", "any", 0, 45000, Some(0.0), Some(2.0), None, None)] },
                ParamSeed { code: "S_OVA", name_en: "Ova & Parasites", name_ar: "الطفيليات والبويضات", unit: "", value_type: "qualitative", standalone: false, standalone_price: 0.0, formula_key: None, high_en: "Active parasitic infestation (e.g., E. histolytica, Giardia, Enterobius).", high_ar: "وجود طفيليات أو بويضات (أميبا، جيارديا، ديدان).", low_en: "", low_ar: "", ranges: vec![rq("Not Seen|Nil|Negative|لا يوجد")] },
            ],
        },
    ]
}
