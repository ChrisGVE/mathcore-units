//! Documents that the readers must refuse, each for the reason that is wrong with
//! it. What concerns only `Dimension`, `Scale` or an atom is, for the greater part,
//! next to the other tests of those types.

use super::*;

const METER: &str = r#"{"kind": "Atom", "value": {"id": "Meter"}}"#;

#[track_caller]
fn assert_refused<T: DeserializeOwned + Debug>(json: &str, reason: &str) {
    let error = serde_json::from_str::<T>(json).expect_err(json).to_string();
    assert!(
        error.contains(reason),
        "{json}: expected `{reason}`, found `{error}`"
    );
}

/// Checks an expression with this content in both orders of `kind` and `value`,
/// because the content is read in another way when the kind is not known yet.
#[track_caller]
fn assert_content_refused(kind: &str, content: &str, reason: &str) {
    let kind = format!(r#""kind": "{kind}""#);
    let value = format!(r#""value": {content}"#);
    assert_refused::<UnitExpression>(&format!("{{{kind}, {value}}}"), reason);
    assert_refused::<UnitExpression>(&format!("{{{value}, {kind}}}"), reason);
}

#[test]
fn a_name_unknown_to_this_version_is_refused() {
    assert_refused::<System>(r#""CGS""#, "unknown variant `CGS`");
    assert_refused::<ConstantId>(r#""SpeedOfSound""#, "unknown variant `SpeedOfSound`");
    assert_refused::<SiPrefix>(r#""Kibi""#, "unknown variant `Kibi`");
    assert_refused::<BinaryOp>(r#""Mod""#, "unknown variant `Mod`");
    assert_refused::<UnaryOp>(r#""Sqrt""#, "unknown variant `Sqrt`");
    assert_refused::<LogOp>(r#""Log""#, "unknown variant `Log`");
}

#[test]
fn a_name_in_another_case_is_refused() {
    assert_refused::<UnitId>(r#""meter""#, "unknown variant `meter`");
}

#[test]
fn a_symbol_in_place_of_a_name_is_refused() {
    assert_refused::<SiPrefix>(r#""k""#, "unknown variant `k`");
}

#[test]
fn an_unknown_kind_of_expression_is_refused() {
    assert_content_refused("Unit", r#"{"id": "Meter"}"#, "unknown variant `Unit`");
}

#[test]
fn an_unknown_prefix_or_reference_is_not_read_as_none() {
    assert_content_refused(
        "Atom",
        r#"{"id": "Meter", "prefix": "Kibi"}"#,
        "unknown variant `Kibi`",
    );
    assert_content_refused(
        "Log",
        &format!(r#"{{"op": "Ln", "argument": {METER}, "reference": "Furlong"}}"#),
        "unknown variant `Furlong`",
    );
}

#[test]
fn an_unknown_field_is_refused_in_every_kind_of_expression() {
    for (kind, content) in [
        ("Atom", r#""id": "Meter""#.to_owned()),
        ("Literal", r#""ratio": "1""#.to_owned()),
        (
            "Binary",
            format!(r#""op": "Mul", "left": {METER}, "right": {METER}"#),
        ),
        ("Unary", format!(r#""op": "Inv", "child": {METER}"#)),
        ("Log", format!(r#""op": "Ln", "argument": {METER}"#)),
    ] {
        assert_content_refused(
            kind,
            &format!(r#"{{{content}, "note": 1}}"#),
            "unknown field `note`",
        );
    }
}

#[test]
fn an_unknown_field_before_the_kind_is_refused() {
    assert_refused::<UnitExpression>(
        r#"{"power": 2, "kind": "Atom", "value": {"id": "Meter"}}"#,
        "power",
    );
}

#[test]
fn a_misspelled_prefix_inside_a_tree_is_refused() {
    assert_content_refused(
        "Unary",
        r#"{"op": "Inv", "child": {"kind": "Atom", "value": {"id": "Meter", "prefx": "Kilo"}}}"#,
        "unknown field `prefx`",
    );
}

#[test]
fn a_repeated_kind_or_value_is_refused() {
    assert_refused::<UnitExpression>(
        r#"{"kind": "Atom", "kind": "Atom", "value": {"id": "Meter"}}"#,
        "duplicate field `kind`",
    );
    assert_refused::<UnitExpression>(
        r#"{"kind": "Atom", "value": {"id": "Meter"}, "kind": "Atom"}"#,
        "duplicate field `kind`",
    );
    assert_refused::<UnitExpression>(
        r#"{"kind": "Atom", "value": {"id": "Meter"}, "value": {"id": "Meter"}}"#,
        "duplicate field `value`",
    );
    assert_refused::<UnitExpression>(
        r#"{"value": {"id": "Meter"}, "value": {"id": "Meter"}, "kind": "Atom"}"#,
        "duplicate field `value`",
    );
}

#[test]
fn a_repeated_operator_or_operand_is_refused() {
    let binary = format!(r#""op": "Mul", "left": {METER}, "right": {METER}"#);
    let unary = format!(r#""op": "Inv", "child": {METER}"#);
    let log = format!(r#""op": "Ln", "argument": {METER}"#);
    for (kind, content, field, value) in [
        ("Binary", &binary, "op", r#""Mul""#),
        ("Binary", &binary, "left", METER),
        ("Binary", &binary, "right", METER),
        ("Unary", &unary, "op", r#""Inv""#),
        ("Unary", &unary, "child", METER),
        ("Log", &log, "op", r#""Ln""#),
        ("Log", &log, "argument", METER),
    ] {
        assert_content_refused(
            kind,
            &format!(r#"{{{content}, "{field}": {value}}}"#),
            &format!("duplicate field `{field}`"),
        );
    }
}

#[test]
fn an_option_repeated_after_a_null_is_refused() {
    assert_content_refused(
        "Atom",
        r#"{"id": "Meter", "prefix": null, "prefix": "Kilo"}"#,
        "duplicate field `prefix`",
    );
    assert_content_refused(
        "Log",
        &format!(r#"{{"op": "Ln", "argument": {METER}, "reference": null, "reference": "Watt"}}"#),
        "duplicate field `reference`",
    );
}

#[test]
fn a_missing_kind_or_value_is_refused() {
    assert_refused::<UnitExpression>(r#"{"value": {"id": "Meter"}}"#, "missing field `kind`");
    assert_refused::<UnitExpression>(r#"{"kind": "Atom"}"#, "missing field `value`");
}

#[test]
fn a_missing_required_field_is_refused() {
    for (kind, content, field) in [
        ("Atom", r#"{"prefix": "Kilo"}"#.to_owned(), "id"),
        ("Literal", r#"{"pi": 1}"#.to_owned(), "ratio"),
        (
            "Binary",
            format!(r#"{{"left": {METER}, "right": {METER}}}"#),
            "op",
        ),
        (
            "Binary",
            format!(r#"{{"op": "Div", "right": {METER}}}"#),
            "left",
        ),
        (
            "Binary",
            format!(r#"{{"op": "Div", "left": {METER}}}"#),
            "right",
        ),
        ("Unary", format!(r#"{{"child": {METER}}}"#), "op"),
        ("Unary", r#"{"op": "Inv"}"#.to_owned(), "child"),
        ("Log", format!(r#"{{"argument": {METER}}}"#), "op"),
        ("Log", r#"{"op": "Ln"}"#.to_owned(), "argument"),
    ] {
        assert_content_refused(kind, &content, &format!("missing field `{field}`"));
    }
}

#[test]
fn a_null_power_of_pi_is_refused_in_a_literal() {
    assert_content_refused("Literal", r#"{"ratio": "1", "pi": null}"#, "expected i32");
}

#[test]
fn an_exponent_below_the_range_is_refused() {
    assert_refused::<Dimension>(r#"{"Time": -2147483649}"#, "expected i32");
}

#[test]
fn an_exponent_that_is_not_a_number_is_refused() {
    assert_refused::<Dimension>(r#"{"Time": null}"#, "expected i32");
    assert_refused::<Dimension>(r#"{"Time": "1"}"#, "expected i32");
}

#[test]
fn a_power_of_pi_below_the_range_is_refused() {
    assert_refused::<Scale>(r#"{"ratio": "1", "pi": -2147483649}"#, "expected i32");
}
