use crate::domain::{ReferenceRange, ResultFlag, Sex};

/// Selects the most specific reference range matching the patient's age (in days), sex, and pregnancy state.
pub fn match_reference_range<'a>(
    ranges: &'a [ReferenceRange],
    age_days: i32,
    sex: Sex,
    is_pregnant: bool,
) -> Option<&'a ReferenceRange> {
    let sex_str = sex.as_str();

    // Score candidates by specificity:
    // 1. Pregnant-specific match when patient is pregnant
    // 2. Exact sex match over "any"
    // 3. Narrower age span (e.g., Newborn 0..28d beats Adult 0..45000d)
    ranges
        .iter()
        .filter(|r| {
            let age_ok = age_days >= r.min_age_days && age_days <= r.max_age_days;
            let sex_ok = r.sex == "any" || r.sex.eq_ignore_ascii_case(sex_str);
            let preg_ok = !r.is_pregnant || (is_pregnant && sex == Sex::Female);
            age_ok && sex_ok && preg_ok
        })
        .max_by_key(|r| {
            let preg_score = if r.is_pregnant && is_pregnant { 100 } else { 0 };
            let sex_score = if r.sex.eq_ignore_ascii_case(sex_str) { 50 } else { 0 };
            let span = (r.max_age_days - r.min_age_days).max(0);
            let span_score = (50_000 - span.min(50_000)) / 1000;
            preg_score + sex_score + span_score
        })
        .or_else(|| ranges.first())
}

/// Evaluates a raw / numeric lab result against the matched reference range.
pub fn evaluate_result(
    raw_value: &str,
    numeric_value: Option<f64>,
    matched: Option<&ReferenceRange>,
) -> ResultFlag {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return ResultFlag::Pending;
    }

    let Some(r) = matched else {
        return ResultFlag::Normal;
    };

    if let Some(val) = numeric_value {
        if let Some(cl) = r.critical_low {
            if val <= cl {
                return ResultFlag::CriticalLow;
            }
        }
        if let Some(ch) = r.critical_high {
            if val >= ch {
                return ResultFlag::CriticalHigh;
            }
        }
        if let Some(lo) = r.low_val {
            if val < lo {
                return ResultFlag::Low;
            }
        }
        if let Some(hi) = r.high_val {
            if val > hi {
                return ResultFlag::High;
            }
        }
        return ResultFlag::Normal;
    }

    // Qualitative comparison (e.g., "Negative" / "Non-Reactive" / "Nil" / "سالب")
    if let Some(ref normal_q) = r.qualitative_normal {
        let lower_val = trimmed.to_lowercase();
        let is_normal = normal_q
            .split('|')
            .any(|opt| opt.trim().to_lowercase() == lower_val);
        if is_normal {
            ResultFlag::QualitativeNormal
        } else {
            ResultFlag::QualitativeAbnormal
        }
    } else {
        ResultFlag::QualitativeNormal
    }
}

/// Formats a clean human-readable reference range string (e.g., "13.5 – 17.5", "< 200", "≥ 40", "Negative").
pub fn format_range_text(r: &ReferenceRange) -> String {
    if let Some(ref q) = r.qualitative_normal {
        return q.split('|').next().unwrap_or(q).trim().to_string();
    }
    match (r.low_val, r.high_val) {
        (Some(lo), Some(hi)) => format!("{} – {}", fmt_num(lo), fmt_num(hi)),
        (None, Some(hi)) => format!("< {}", fmt_num(hi)),
        (Some(lo), None) => format!("≥ {}", fmt_num(lo)),
        (None, None) => "—".to_string(),
    }
}

/// Returns normalized 0.0..=1.0 marker position for visual range bar rendering on reports & UI.
/// Normal zone spans 0.25..=0.75; below low maps into 0.05..0.25; above high maps into 0.75..0.95.
pub fn range_bar_position(val: f64, low: Option<f64>, high: Option<f64>) -> Option<f64> {
    match (low, high) {
        (Some(lo), Some(hi)) if hi > lo => {
            let span = hi - lo;
            if val < lo {
                let ratio = ((lo - val) / span).min(1.0);
                Some((0.25 - ratio * 0.20).clamp(0.04, 0.24))
            } else if val > hi {
                let ratio = ((val - hi) / span).min(1.0);
                Some((0.75 + ratio * 0.20).clamp(0.76, 0.96))
            } else {
                let t = (val - lo) / span;
                Some(0.25 + t * 0.50)
            }
        }
        (None, Some(hi)) if hi > 0.0 => {
            if val <= hi {
                Some((0.15 + (val / hi).clamp(0.0, 1.0) * 0.60).clamp(0.15, 0.75))
            } else {
                let over = ((val - hi) / hi).min(1.0);
                Some((0.75 + over * 0.21).clamp(0.76, 0.96))
            }
        }
        (Some(lo), None) if lo > 0.0 => {
            if val >= lo {
                let above = ((val - lo) / lo).min(1.0);
                Some((0.35 + above * 0.40).clamp(0.35, 0.75))
            } else {
                let ratio = (val / lo).clamp(0.0, 1.0);
                Some(0.05 + ratio * 0.20)
            }
        }
        _ => None,
    }
}

fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else if (v * 10.0 - (v * 10.0).round()).abs() < 1e-5 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_range(
        label: &str,
        sex: &str,
        min_d: i32,
        max_d: i32,
        preg: bool,
        lo: Option<f64>,
        hi: Option<f64>,
        cl: Option<f64>,
        ch: Option<f64>,
    ) -> ReferenceRange {
        ReferenceRange {
            id: 1,
            parameter_id: 1,
            group_label_en: label.into(),
            group_label_ar: label.into(),
            sex: sex.into(),
            min_age_days: min_d,
            max_age_days: max_d,
            is_pregnant: preg,
            low_val: lo,
            high_val: hi,
            critical_low: cl,
            critical_high: ch,
            qualitative_normal: None,
        }
    }

    #[test]
    fn matches_newborn_infant_teen_adult_and_pregnant_correctly() {
        let ranges = vec![
            mk_range("Newborn", "any", 0, 28, false, Some(13.5), Some(22.0), Some(7.0), Some(24.0)),
            mk_range("Infant", "any", 29, 365, false, Some(10.5), Some(13.5), Some(7.0), Some(20.0)),
            mk_range("Teen Male", "male", 4380, 6569, false, Some(13.0), Some(16.0), Some(7.0), Some(20.0)),
            mk_range("Adult Male", "male", 6570, 45000, false, Some(13.5), Some(17.5), Some(7.0), Some(20.0)),
            mk_range("Adult Female", "female", 6570, 45000, false, Some(12.0), Some(16.0), Some(7.0), Some(20.0)),
            mk_range("Pregnant", "female", 5475, 18250, true, Some(11.0), Some(14.5), Some(7.0), Some(19.0)),
        ];

        assert_eq!(match_reference_range(&ranges, 5, Sex::Male, false).unwrap().group_label_en, "Newborn");
        assert_eq!(match_reference_range(&ranges, 180, Sex::Female, false).unwrap().group_label_en, "Infant");
        assert_eq!(match_reference_range(&ranges, 15 * 365, Sex::Male, false).unwrap().group_label_en, "Teen Male");
        assert_eq!(match_reference_range(&ranges, 30 * 365, Sex::Male, false).unwrap().group_label_en, "Adult Male");
        assert_eq!(match_reference_range(&ranges, 30 * 365, Sex::Female, false).unwrap().group_label_en, "Adult Female");
        assert_eq!(match_reference_range(&ranges, 28 * 365, Sex::Female, true).unwrap().group_label_en, "Pregnant");
    }

    #[test]
    fn evaluates_normal_high_low_and_critical_flags() {
        let r = mk_range("Adult Male", "male", 6570, 45000, false, Some(13.5), Some(17.5), Some(7.0), Some(20.0));
        assert_eq!(evaluate_result("15.0", Some(15.0), Some(&r)), ResultFlag::Normal);
        assert_eq!(evaluate_result("11.2", Some(11.2), Some(&r)), ResultFlag::Low);
        assert_eq!(evaluate_result("18.4", Some(18.4), Some(&r)), ResultFlag::High);
        assert_eq!(evaluate_result("6.2", Some(6.2), Some(&r)), ResultFlag::CriticalLow);
        assert_eq!(evaluate_result("21.0", Some(21.0), Some(&r)), ResultFlag::CriticalHigh);
    }
}
