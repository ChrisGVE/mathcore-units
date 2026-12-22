//! `StaticScale` and `Scale`: the normal form and its limits, the exact
//! conversion from one to the other, and the wire format behind the `serde`
//! feature.

use mathcore_units::{BigRational, Scale, StaticScale};

/// 2¹²⁷ − 1, the largest `i128`. It is prime.
const LARGEST: i128 = 170_141_183_460_469_231_731_687_303_715_884_105_727;
/// −2¹²⁷, the smallest `i128`.
const SMALLEST: i128 = -170_141_183_460_469_231_731_687_303_715_884_105_728;

fn ratio(text: &str) -> BigRational {
    text.parse().expect("the test gives a valid ratio")
}

mod static_scale {
    use super::*;

    /// Checks the normal form of `num / den · 10^exp10`.
    #[track_caller]
    fn assert_normal_form(input: (i128, i128, i32), normal: (i128, i128, i32)) {
        let scale = StaticScale::new(input.0, input.1, input.2, 0);
        assert_eq!((scale.num(), scale.den(), scale.exp10()), normal);
    }

    #[test]
    fn a_number_in_normal_form_is_kept() {
        assert_normal_form((5, 9, -2), (5, 9, -2));
    }

    #[test]
    fn a_common_factor_is_removed() {
        assert_normal_form((21, 9, 0), (7, 3, 0));
    }

    #[test]
    fn tens_in_the_numerator_move_to_the_exponent() {
        assert_normal_form((149_597_870_700, 1, 0), (1_495_978_707, 1, 2));
    }

    #[test]
    fn tens_in_the_denominator_move_to_the_exponent() {
        assert_normal_form((7, 3000, 0), (7, 3, -3));
    }

    #[test]
    fn a_two_in_the_denominator_becomes_a_five_over_ten() {
        assert_normal_form((1, 2, 0), (5, 1, -1));
    }

    #[test]
    fn a_five_in_the_denominator_becomes_a_two_over_ten() {
        assert_normal_form((1, 5, 0), (2, 1, -1));
    }

    #[test]
    fn unequal_powers_of_two_and_five_leave_the_denominator() {
        // 1/180 = 5/9 · 10⁻²
        assert_normal_form((1, 180, 0), (5, 9, -2));
    }

    #[test]
    fn a_torr_in_pascals_is_brought_to_normal_form() {
        // 101325/760 = 20265/152 = 20265 · 125 / (19 · 1000)
        assert_normal_form((101_325, 760, 0), (2_533_125, 19, -3));
    }

    #[test]
    fn the_sign_is_carried_by_the_numerator() {
        assert_normal_form((1, -3, 0), (-1, 3, 0));
    }

    #[test]
    fn two_negative_signs_cancel() {
        assert_normal_form((-1, -3, 0), (1, 3, 0));
    }

    #[test]
    fn zero_has_one_form() {
        let zero = StaticScale::new(0, -7, 5, 3);
        assert_eq!(
            (zero.num(), zero.den(), zero.exp10(), zero.pi()),
            (0, 1, 0, 0)
        );
    }

    #[test]
    fn the_power_of_pi_is_kept() {
        assert_eq!(StaticScale::new(1, 180, 0, 1).pi(), 1);
        assert_eq!(StaticScale::new(648_000, 1, 0, -1).pi(), -1);
    }

    #[test]
    fn equal_values_are_equal_however_they_are_written() {
        let tenth = StaticScale::new(1, 10, 0, 0);
        assert_eq!(tenth, StaticScale::new(1, 1, -1, 0));
        assert_eq!(tenth, StaticScale::new(-300, -3, -3, 0));
    }

    #[test]
    fn a_different_power_of_pi_is_a_different_number() {
        assert_ne!(StaticScale::new(2, 1, 0, 1), StaticScale::new(2, 1, 0, 0));
    }

    #[test]
    fn a_scale_can_be_a_static() {
        static DEGREE: StaticScale = StaticScale::new(1, 180, 0, 1);
        assert_eq!(DEGREE, StaticScale::new(5, 9, -2, 1));
    }

    #[test]
    fn small_fractions_keep_their_value_and_obey_every_rule_of_the_normal_form() {
        for num in -60..=60_i128 {
            for den in (-60..=60_i128).filter(|&den| den != 0) {
                let scale = StaticScale::new(num, den, 0, 0);
                let expected = BigRational::new(num.into(), den.into());
                assert_eq!(*Scale::from(scale).ratio(), expected, "{num}/{den}");

                let stored = BigRational::new_raw(scale.num().into(), scale.den().into());
                assert_eq!(stored.numer(), stored.reduced().numer(), "{num}/{den}");
                assert!(scale.den() > 0, "{num}/{den}");
                assert!(scale.den() % 2 != 0 && scale.den() % 5 != 0, "{num}/{den}");
                assert!(num == 0 || scale.num() % 10 != 0, "{num}/{den}");
            }
        }
    }

    #[test]
    #[should_panic(expected = "the denominator of a scale is zero")]
    fn a_zero_denominator_panics() {
        StaticScale::new(1, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "the denominator of a scale is zero")]
    fn zero_over_zero_panics() {
        StaticScale::new(0, 0, 0, 0);
    }

    #[test]
    fn the_smallest_numerator_is_accepted() {
        assert_normal_form((SMALLEST, 1, 0), (SMALLEST, 1, 0));
    }

    #[test]
    fn the_smallest_integer_over_itself_is_one() {
        assert_normal_form((SMALLEST, SMALLEST, 0), (1, 1, 0));
    }

    #[test]
    #[should_panic(expected = "the numerator of a scale does not fit")]
    fn the_smallest_integer_negated_panics() {
        StaticScale::new(SMALLEST, -1, 0, 0);
    }

    #[test]
    fn the_largest_denominator_is_accepted() {
        assert_normal_form((1, LARGEST, 0), (1, LARGEST, 0));
    }

    #[test]
    #[should_panic(expected = "the numerator of a scale does not fit")]
    fn a_denominator_whose_power_of_five_is_too_large_panics() {
        // 1 / 2¹²⁷ = 5¹²⁷ · 10⁻¹²⁷
        StaticScale::new(1, SMALLEST, 0, 0);
    }

    #[test]
    #[should_panic(expected = "the numerator of a scale does not fit")]
    fn a_numerator_that_grows_out_of_range_panics() {
        // (2¹²⁷ − 1) / 2 = 5 · (2¹²⁷ − 1) · 10⁻¹
        StaticScale::new(LARGEST, 2, 0, 0);
    }

    #[test]
    fn the_largest_numerator_over_ten_does_not_overflow_on_the_way() {
        assert_normal_form((LARGEST, 10, 0), (LARGEST, 1, -1));
    }

    #[test]
    fn the_smallest_numerator_over_ten_does_not_overflow_on_the_way() {
        assert_normal_form((SMALLEST, 10, 0), (SMALLEST, 1, -1));
    }

    #[test]
    fn a_large_numerator_reduced_by_the_denominator_does_not_overflow_on_the_way() {
        // 3 · 10³⁷ / 6 = 5 · 10³⁶
        let three_times_a_power_of_ten = 30_000_000_000_000_000_000_000_000_000_000_000_000;
        assert_normal_form((three_times_a_power_of_ten, 6, 0), (5, 1, 36));
    }

    #[test]
    fn the_extreme_exponents_are_accepted() {
        assert_normal_form((100, 1, i32::MAX - 2), (1, 1, i32::MAX));
        assert_normal_form((1, 100, i32::MIN + 2), (1, 1, i32::MIN));
    }

    #[test]
    fn tens_that_cancel_do_not_overflow_the_exponent() {
        assert_normal_form((10, 10, i32::MAX), (1, 1, i32::MAX));
        assert_normal_form((10, 10, i32::MIN), (1, 1, i32::MIN));
    }

    #[test]
    #[should_panic(expected = "the power of ten of a scale does not fit")]
    fn an_exponent_above_the_range_panics() {
        StaticScale::new(10, 1, i32::MAX, 0);
    }

    #[test]
    #[should_panic(expected = "the power of ten of a scale does not fit")]
    fn an_exponent_below_the_range_panics() {
        StaticScale::new(1, 10, i32::MIN, 0);
    }
}

mod scale {
    use super::*;

    #[test]
    fn the_ratio_and_the_power_of_pi_are_read_back() {
        let degree = Scale::new(ratio("1/180"), 1);
        assert_eq!(*degree.ratio(), ratio("1/180"));
        assert_eq!(degree.pi(), 1);
    }

    #[test]
    fn a_ratio_not_in_lowest_terms_is_reduced() {
        let scale = Scale::new(BigRational::new_raw(2.into(), (-360).into()), 1);
        assert_eq!(*scale.ratio().numer(), (-1).into());
        assert_eq!(*scale.ratio().denom(), 180.into());
    }

    #[test]
    fn zero_has_no_power_of_pi() {
        let zero = Scale::new(BigRational::new_raw(0.into(), 7.into()), 3);
        assert_eq!(zero.pi(), 0);
        assert_eq!(zero, Scale::new(ratio("0"), 0));
    }

    #[test]
    fn a_different_power_of_pi_is_a_different_number() {
        assert_ne!(Scale::new(ratio("2"), 1), Scale::new(ratio("2"), 0));
    }

    #[test]
    #[should_panic(expected = "denominator")]
    fn a_zero_denominator_panics() {
        Scale::new(BigRational::new_raw(1.into(), 0.into()), 0);
    }
}

mod scale_from_static_scale {
    use super::*;

    #[test]
    fn a_fraction_and_its_power_of_pi_are_kept() {
        assert_eq!(
            Scale::from(StaticScale::new(1, 180, 0, 1)),
            Scale::new(ratio("1/180"), 1)
        );
    }

    #[test]
    fn a_positive_power_of_ten_is_written_out() {
        assert_eq!(
            Scale::from(StaticScale::new(37, 1, 9, 0)),
            Scale::new(ratio("37000000000"), 0)
        );
    }

    #[test]
    fn a_negative_power_of_ten_is_written_out() {
        // The elementary charge, 1.602176634 × 10⁻¹⁹, in lowest terms.
        assert_eq!(
            Scale::from(StaticScale::new(1_602_176_634, 1, -28, 0)),
            Scale::new(ratio("801088317/5000000000000000000000000000"), 0)
        );
    }

    #[test]
    fn a_number_beyond_128_bits_is_exact() {
        assert_eq!(
            Scale::from(StaticScale::new(SMALLEST, 1, 3, 0)),
            Scale::new(ratio("-170141183460469231731687303715884105728000"), 0)
        );
    }

    #[test]
    fn zero_stays_zero() {
        assert_eq!(
            Scale::from(StaticScale::new(0, 1, 0, 0)),
            Scale::new(ratio("0"), 0)
        );
    }
}

#[cfg(feature = "serde")]
mod wire {
    use super::*;

    fn write(scale: &Scale) -> String {
        serde_json::to_string(scale).expect("a scale can be written")
    }

    #[track_caller]
    fn assert_read(json: &str, expected: Scale) {
        assert_eq!(serde_json::from_str::<Scale>(json).unwrap(), expected);
    }

    #[track_caller]
    fn assert_refused(json: &str, reason: &str) {
        let error = serde_json::from_str::<Scale>(json)
            .expect_err(json)
            .to_string();
        assert!(
            error.contains(reason),
            "{json}: expected `{reason}`, found `{error}`"
        );
    }

    #[test]
    fn a_fraction_with_a_power_of_pi_is_written() {
        assert_eq!(
            write(&Scale::new(ratio("1/180"), 1)),
            r#"{"ratio":"1/180","pi":1}"#
        );
    }

    #[test]
    fn an_integer_has_no_denominator_and_a_zero_power_of_pi_is_left_out() {
        assert_eq!(write(&Scale::new(ratio("1000"), 0)), r#"{"ratio":"1000"}"#);
    }

    #[test]
    fn negative_numbers_are_written_with_a_minus_sign() {
        assert_eq!(
            write(&Scale::new(ratio("-5/9"), -1)),
            r#"{"ratio":"-5/9","pi":-1}"#
        );
    }

    #[test]
    fn a_fraction_with_a_power_of_pi_is_read() {
        assert_read(
            r#"{"ratio": "-1/180", "pi": 1}"#,
            Scale::new(ratio("-1/180"), 1),
        );
    }

    #[test]
    fn a_missing_power_of_pi_is_zero() {
        assert_read(r#"{"ratio": "1000"}"#, Scale::new(ratio("1000"), 0));
    }

    #[test]
    fn a_power_of_pi_of_zero_is_read() {
        assert_read(
            r#"{"ratio": "1000", "pi": 0}"#,
            Scale::new(ratio("1000"), 0),
        );
    }

    #[test]
    fn a_number_beyond_128_bits_keeps_every_digit() {
        let json = r#"{"ratio":"1000000000000000000000000000000000000000000000001/3"}"#;
        let scale: Scale = serde_json::from_str(json).unwrap();
        assert_eq!(write(&scale), json);
    }

    #[test]
    fn a_ratio_not_in_lowest_terms_is_reduced() {
        assert_read(r#"{"ratio": "2/360"}"#, Scale::new(ratio("1/180"), 0));
    }

    #[test]
    fn leading_zeros_and_a_negative_zero_have_the_accepted_form() {
        assert_read(r#"{"ratio": "007/010"}"#, Scale::new(ratio("7/10"), 0));
        assert_read(r#"{"ratio": "-0"}"#, Scale::new(ratio("0"), 0));
    }

    #[test]
    fn zero_loses_its_power_of_pi_on_reading() {
        assert_read(r#"{"ratio": "0/5", "pi": 2}"#, Scale::new(ratio("0"), 0));
    }

    #[test]
    fn a_ratio_of_another_form_is_refused() {
        for text in [
            "", "-", "/", "1/", "/2", "+1", "--1", "1/-2", "1/+2", "1/2/3", "1_000", " 1", "1 ",
            "1 /2", "1.5", "1e3", "0x10", "٣",
        ] {
            assert_refused(&format!(r#"{{"ratio": "{text}"}}"#), "a ratio of the form");
        }
    }

    #[test]
    fn a_zero_denominator_is_refused() {
        assert_refused(r#"{"ratio": "1/0"}"#, "denominator");
        assert_refused(r#"{"ratio": "0/00"}"#, "denominator");
    }

    #[test]
    fn a_ratio_given_as_a_number_is_refused() {
        assert_refused(r#"{"ratio": 1000}"#, "expected a string");
    }

    #[test]
    fn a_missing_ratio_is_refused() {
        assert_refused(r#"{"pi": 1}"#, "missing field `ratio`");
    }

    #[test]
    fn a_null_power_of_pi_is_refused() {
        assert_refused(r#"{"ratio": "1", "pi": null}"#, "expected i32");
    }

    #[test]
    fn a_power_of_pi_outside_the_range_is_refused() {
        assert_refused(r#"{"ratio": "1", "pi": 2147483648}"#, "expected i32");
    }

    #[test]
    fn an_unknown_field_is_refused() {
        assert_refused(r#"{"ratio": "1", "exp": 3}"#, "unknown field `exp`");
    }

    #[test]
    fn a_repeated_field_is_refused() {
        assert_refused(r#"{"ratio": "1", "ratio": "1"}"#, "duplicate field `ratio`");
        assert_refused(
            r#"{"ratio": "1", "pi": 0, "pi": 1}"#,
            "duplicate field `pi`",
        );
    }

    #[test]
    fn an_array_of_the_fields_is_refused() {
        assert_refused(r#"["1/180", 1]"#, "expected an object with a `ratio`");
    }
}
