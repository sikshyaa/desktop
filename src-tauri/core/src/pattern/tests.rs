use super::*;
use crate::pattern::presets;

fn compile(src: &str) -> Pattern {
    Pattern::compile(src).unwrap_or_else(|e| panic!("{e}"))
}

fn dlc() -> Pattern {
    compile(presets::DLC.pattern)
}

fn skipped(r: Result<Entry, Rejection>) -> String {
    match r {
        Err(Rejection::Skipped(m)) => m,
        other => panic!("expected a skip, got {other:?}"),
    }
}

/// Evaluates an expression with class=8, subject="Maths", lesson="2.1".
fn ev(expr: &str) -> Result<String, String> {
    let p = compile(&format!(
        "match \"{{class}} {{subject}} {{lesson}}\"\nlet teacher = text({expr})"
    ));
    match p.parse("8 Maths 2.1.mp4") {
        Ok(e) => Ok(e.teacher),
        Err(r) => Err(r.to_string()),
    }
}

// ---------------------------------------------------------------- compiling

#[test]
fn compile_requires_a_match() {
    let e = Pattern::compile("# nothing here\nextensions \"mp4\"").unwrap_err();
    assert!(e.message.contains("at least one `match"));
}

#[test]
fn compile_requires_class_and_subject() {
    let e = Pattern::compile("match \"{subject}\"").unwrap_err();
    assert!(e.message.contains("`class` is required"), "{e}");
    let e = Pattern::compile("match \"{class}[ {subject}]\"").unwrap_err();
    assert!(e.message.contains("`subject` is required"), "{e}");
    let e = Pattern::compile("match \"{class} {subject}\"\nmatch \"{class}\"").unwrap_err();
    assert!(e.message.contains("missing from \"{class}\""), "{e}");
    // A conditional let is not enough...
    assert!(Pattern::compile("match \"{class}\"\nlet subject = \"x\" when true").is_err());
    // ...but an unconditional one is.
    let p = compile("match \"{class}\"\nlet subject = \"General\"");
    assert_eq!(p.parse("8.mp4").unwrap().subject, "General");
}

#[test]
fn compile_propagates_lexer_and_parser_errors() {
    assert!(
        Pattern::compile("match \"{class}")
            .unwrap_err()
            .message
            .contains("unterminated")
    );
    assert!(
        Pattern::compile("bogus")
            .unwrap_err()
            .message
            .contains("unknown statement")
    );
}

#[test]
fn pattern_error_display() {
    let e = PatternError::new(2, 5, "oops");
    assert_eq!(e.to_string(), "line 2, column 5: oops");
}

#[test]
fn extensions_default_to_mp4_and_are_case_insensitive() {
    let p = compile("match \"{class} {subject}\"");
    assert_eq!(p.extensions(), ["mp4"]);
    assert!(p.is_video("8 Maths.MP4"));
    assert!(!p.is_video("8 Maths.mkv"));
    assert!(!p.is_video(".mp4"));
    let p = compile("extensions \"mkv\", \"webm\"\nmatch \"{class} {subject}\"");
    assert!(p.is_video("dir/8 Maths.MKV"));
    assert!(!p.is_video("8 Maths.mp4"));
    assert_eq!(p.parse("notes.txt"), Err(Rejection::NotVideo));
    assert_eq!(
        Rejection::NotVideo.to_string(),
        "not a video file this pattern reads"
    );
}

#[test]
fn templates_are_listed() {
    assert_eq!(dlc().templates().len(), 2);
}

// ---------------------------------------------------------------- matching

#[test]
fn first_fitting_match_wins_and_number_fields_are_typed() {
    let p = compile("match \"{subject} {class}\"\nmatch \"{class} {subject}\"");
    let e = p.parse("Maths 8.mp4").unwrap();
    assert_eq!((e.class, e.subject.as_str()), (8, "Maths"));
    // "8" is not a subject problem, but "Maths" is not a class: falls through.
    let e = p.parse("8 Maths.mp4").unwrap();
    assert_eq!((e.class, e.subject.as_str()), (8, "Maths"));
}

#[test]
fn reports_why_nothing_matched() {
    let p = compile("match \"Class {class} - {subject}\"");
    assert_eq!(
        skipped(p.parse("random.mp4")),
        "name does not match \"Class {class} - {subject}\""
    );
    assert_eq!(
        skipped(p.parse("Class x - Maths.mp4")),
        "class \"x\" is not a whole number"
    );
    assert_eq!(
        skipped(p.parse("Class -3 - Maths.mp4")),
        "class \"-3\" is not a whole number"
    );
    let p = compile("match \"{class} {subject}\"\nmatch \"{class}/{subject}\"");
    assert_eq!(
        skipped(p.parse("x.mp4")),
        "name does not match any of: \"{class} {subject}\", \"{class}/{subject}\""
    );
    let p = compile("match \"{class} {subject} {chapter}\"");
    assert_eq!(
        skipped(p.parse("8 Maths one.mp4")),
        "chapter \"one\" is not a whole number"
    );
}

#[test]
fn chapter_defaults_to_lesson_major_and_is_readable_by_rules() {
    let p =
        compile("match \"{class} {subject} {lesson}\"\nlet chapter_title = \"Chapter {chapter}\"");
    let e = p.parse("8 Maths 3.10.mp4").unwrap();
    assert_eq!(e.chapter, 3);
    assert_eq!(e.lesson, "3.10");
    assert_eq!(e.chapter_title, "Chapter 3");
    let p = compile("match \"{class} {subject} {lesson} {chapter}\"");
    assert_eq!(p.parse("8 Maths 3.1 7.mp4").unwrap().chapter, 7);
    let p = compile("match \"{class} {subject}\"");
    let e = p.parse("8 Maths.mp4").unwrap();
    assert_eq!((e.chapter, e.lesson.as_str()), (0, ""));
    assert_eq!(e.syllabus, Syllabus::New);
}

#[test]
fn let_can_set_any_field() {
    let p = compile(
        "match \"{class} {subject}\"
let teacher = \"T\"
let lesson = \"4.2\"
let chapter_title = upper(subject)
let lesson_title = \"L\"
let syllabus = \"old\"
let class = class + 1
let chapter = 9",
    );
    let e = p.parse("8 Maths.mp4").unwrap();
    assert_eq!(e.teacher, "T");
    assert_eq!(e.lesson, "4.2");
    assert_eq!(e.chapter, 9);
    assert_eq!(e.chapter_title, "MATHS");
    assert_eq!(e.syllabus, Syllabus::Old);
    assert_eq!(e.class, 9);
    // class may also be assigned as text holding a number
    let p = compile("match \"{subject}\"\nlet class = \"10\"");
    assert_eq!(p.parse("Maths.mp4").unwrap().class, 10);
}

#[test]
fn final_values_are_validated() {
    let base = "match \"{class} {subject}\"\n";
    let cases = [
        ("let class = \"x\"", "class \"x\" is not a whole number"),
        ("let class = \"\"", "class was not set"),
        ("let chapter = -1", "chapter \"-1\" is not a whole number"),
        (
            "let lesson = \"abc\"",
            "lesson number \"abc\" is not a number like 1.2",
        ),
        (
            "let syllabus = \"NEWW\"",
            "syllabus \"NEWW\" must be OLD or NEW",
        ),
        (
            "let teacher = true",
            "teacher must be text, got true/false true",
        ),
    ];
    for (rule, want) in cases {
        let p = compile(&format!("{base}{rule}"));
        assert_eq!(skipped(p.parse("8 Maths.mp4")), want, "{rule}");
    }
}

#[test]
fn warn_and_reject() {
    let p = compile(
        "match \"{class} {subject}\"
warn \"small class {class}\" when class < 5
reject \"no art please\" when lower(subject) == \"art\"
warn \"always\"",
    );
    let e = p.parse("3 Maths.mp4").unwrap();
    assert_eq!(e.warnings, vec!["small class 3", "always"]);
    assert_eq!(p.parse("8 Maths.mp4").unwrap().warnings, vec!["always"]);
    assert_eq!(skipped(p.parse("8 ART.mp4")), "no art please");
}

#[test]
fn rule_errors_name_the_line() {
    let p = compile("match \"{class} {subject}\"\n\nwarn \"x\" when class");
    assert_eq!(
        skipped(p.parse("8 Maths.mp4")),
        "pattern line 3: `when` needs true or false, got number \"8\""
    );
    let p = compile("match \"{class} {subject}\"\nlet teacher = 1 / 0");
    assert_eq!(
        skipped(p.parse("8 Maths.mp4")),
        "pattern line 2: division by zero"
    );
    let p = compile("match \"{class} {subject}\"\nwarn int(subject)");
    assert!(skipped(p.parse("8 Maths.mp4")).starts_with("pattern line 2: int():"));
    let p = compile("match \"{class} {subject}\"\nreject 1 - \"a\"");
    assert!(skipped(p.parse("8 Maths.mp4")).contains("arithmetic needs numbers"));
    let p = compile("match \"{class} {subject}\"\nwarn \"x\" when 1 < \"a\"");
    assert!(skipped(p.parse("8 Maths.mp4")).contains("cannot compare"));
}

// ------------------------------------------------------------- expressions

#[test]
fn expression_values() {
    assert_eq!(ev("subject"), Ok("Maths".into()));
    assert_eq!(ev("class"), Ok("8".into()));
    assert_eq!(ev("rest"), Ok("".into()));
    assert_eq!(
        ev("\"Class {class}: {subject}\""),
        Ok("Class 8: Maths".into())
    );
    assert_eq!(ev("[1, \"a\", true]"), Ok("[1, \"a\", true]".into()));
    assert_eq!(ev("major(lesson) * 10 + minor(lesson)"), Ok("21".into()));
}

#[test]
fn arithmetic() {
    assert_eq!(ev("1 + 2 * 3 - 4"), Ok("3".into()));
    assert_eq!(ev("7 / 2"), Ok("3".into()));
    assert_eq!(ev("7 % 4"), Ok("3".into()));
    assert_eq!(ev("-class"), Ok("-8".into()));
    assert_eq!(ev("\"Class \" + class"), Ok("Class 8".into()));
    assert_eq!(ev("class + \"th\""), Ok("8th".into()));
    let overflow = "9223372036854775807";
    assert!(
        ev(&format!("{overflow} + 1"))
            .unwrap_err()
            .contains("overflow")
    );
    assert!(
        ev(&format!("0 - {overflow} - 2"))
            .unwrap_err()
            .contains("overflow")
    );
    assert!(
        ev(&format!("{overflow} * 2"))
            .unwrap_err()
            .contains("overflow")
    );
    assert!(
        ev(&format!("(0 - {overflow} - 1) / -1"))
            .unwrap_err()
            .contains("overflow")
    );
    assert!(
        ev(&format!("-(0 - {overflow} - 1)"))
            .unwrap_err()
            .contains("overflow")
    );
    assert!(ev("1 % 0").unwrap_err().contains("division by zero"));
    assert!(
        ev("true + 1")
            .unwrap_err()
            .contains("cannot add true/false and number")
    );
    assert!(ev("-\"a\"").unwrap_err().contains("`-` needs a number"));
}

#[test]
fn comparisons_and_logic() {
    assert_eq!(ev("class == 8"), Ok("true".into()));
    assert_eq!(ev("class == \"8\""), Ok("false".into()));
    assert_eq!(ev("class != 8"), Ok("false".into()));
    assert_eq!(ev("class < 9"), Ok("true".into()));
    assert_eq!(ev("class <= 8"), Ok("true".into()));
    assert_eq!(ev("class > 8"), Ok("false".into()));
    assert_eq!(ev("class >= 9"), Ok("false".into()));
    assert_eq!(ev("\"a\" < \"b\""), Ok("true".into()));
    assert_eq!(ev("subject in [\"Maths\", \"Science\"]"), Ok("true".into()));
    assert_eq!(ev("\"at\" in subject"), Ok("true".into()));
    assert!(
        ev("1 in 2")
            .unwrap_err()
            .contains("`in` needs a list or text")
    );
    assert_eq!(ev("not true"), Ok("false".into()));
    assert_eq!(ev("true and false"), Ok("false".into()));
    assert_eq!(ev("false or true"), Ok("true".into()));
    // Short-circuiting skips the right-hand side.
    assert_eq!(ev("false and 1 / 0 == 1"), Ok("false".into()));
    assert_eq!(ev("true or 1 / 0 == 1"), Ok("true".into()));
    assert!(
        ev("not 1")
            .unwrap_err()
            .contains("`not` needs true or false")
    );
    assert!(
        ev("1 and true")
            .unwrap_err()
            .contains("`and` needs true or false")
    );
    assert!(
        ev("1 or true")
            .unwrap_err()
            .contains("`or` needs true or false")
    );
    assert!(ev("[1 / 0]").unwrap_err().contains("division by zero"));
    assert!(ev("upper(1 / 0)").unwrap_err().contains("division by zero"));
}

// ------------------------------------------------------- DLC compatibility

/// What the legacy DLC app read from a name: a verbatim port of its parser
/// (split on every hyphen). The new pattern must agree whenever it accepted
/// a name.
#[derive(Debug, PartialEq)]
struct Legacy {
    teacher: String,
    lesson: String,
    chapter: u32,
    chapter_title: String,
    lesson_title: String,
    subject: String,
    old: bool,
    class: u32,
}

fn legacy_parse(name: &str) -> Option<Legacy> {
    let stem = &name[..name.len() - 4];
    let items: Vec<&str> = stem.split('-').collect();
    if items.len() < 7 {
        return None;
    }
    let number: f64 = items[1].trim().parse().ok()?;
    let class: i64 = items[6].trim().parse().ok()?;
    if !(number.is_finite() && number >= 0.0) {
        return None; // the deliberate change: NaN/Inf/negative are rejected now
    }
    Some(Legacy {
        teacher: items[0].trim().into(),
        lesson: items[1].trim().into(),
        chapter: number.floor() as u32,
        chapter_title: items[2].trim().into(),
        lesson_title: items[3].trim().into(),
        subject: items[4].trim().into(),
        old: items[5].trim().eq_ignore_ascii_case("OLD"),
        class: class as u32,
    })
}

const COMPAT_CORPUS: &[&str] = &[
    "Arjun Khatiwada - 1.2 - Factorization of Polynomials - Polynomials in Maths - Mathematics - OLD - 8 .mp4",
    "Arjun Khatiwada - 1.1 - Factorization of Polynomials - Polynomials in Maths - Mathematics - OLD - 8 .mp4",
    "Arjun Khatiwada - 1.10 - Factorization of Polynomials - Polynomials in Maths real 1.10 - Mathematics - OLD - 8 .mp4",
    "Arjun Khatiwada - 1.3 - Factorization of Polynomials - Polynomials in Maths v2 - Mathematics - OLD - 8 .mp4",
    "Arjun Khatiwada-1.2-Factorization-Polynomials-Mathematics-OLD-8.mp4",
    "Arjun Khatiwada -1.2- Factorization - Polynomials -Mathematics- OLD -8.mp4",
    "  Arjun Khatiwada  -  2  -  Sets  -  Intro  -  Maths  -  NEW  -  10  .mp4",
    "Arjun Khatiwada - 01.05 - Sets - Intro - Maths - NEW - 09 .mp4",
    "Arjun Khatiwada - 3 - Sets - Intro - Maths - NEW - 9.mp4",
    "Arjun Khatiwada - +1.5 - Sets - Intro - Maths - NEW - +9.mp4",
    "Arjun Khatiwada - 1e1 - Sets - Intro - Maths - NEW - 9.mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEW - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - new - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - old - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEWW - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science -  - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEW - 9 - final.mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEW - 9 - final - v2.mp4",
    " - 2.1 - Light - Reflection - Science - NEW - 9 .mp4",
    "Sita Rai - 2.1 -  -  - Science - NEW - 9 .mp4",
    "राम शर्मा - 4.2 - व्याकरण - सन्धि - नेपाली - NEW - 7 .mp4",
    "Ram Sharma - 4.2 - Vyakaran - Sandhi - नेपाली - OLD - 7 .mp4",
    "Ram-Prasad Sharma - 2.1 - Light - Mid-term Review - Science - NEW - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEW .mp4",
    "Sita Rai - two - Light - Reflection - Science - NEW - 9 .mp4",
    "Sita Rai - 2.1 - Light - Reflection - Science - NEW - nine .mp4",
    "Sita Rai - 2.1.3 - Light - Reflection - Science - NEW - 9 .mp4",
    "random video.mp4",
    "a.mp4",
    "T - NaN - C - L - S - NEW - 8.mp4",
];

#[test]
fn dlc_preset_agrees_with_the_legacy_parser() {
    let p = dlc();
    let mut checked = 0;
    for name in COMPAT_CORPUS {
        let Some(want) = legacy_parse(name) else {
            continue;
        };
        let e = p
            .parse(name)
            .unwrap_or_else(|r| panic!("{name:?}: legacy accepted it, pattern said {r}"));
        let got = Legacy {
            teacher: e.teacher,
            lesson: e.lesson,
            chapter: e.chapter,
            chapter_title: e.chapter_title,
            lesson_title: e.lesson_title,
            subject: e.subject,
            old: e.syllabus == Syllabus::Old,
            class: e.class,
        };
        assert_eq!(got, want, "{name:?}");
        checked += 1;
    }
    assert!(checked >= 20, "only {checked} names were checked");
}

#[test]
fn dlc_reads_hyphenated_fields() {
    let e = dlc()
        .parse("Ram-Prasad Sharma - 2.1 - Light - Mid-term Review - Science - NEW - 9 .mp4")
        .unwrap();
    assert_eq!(e.teacher, "Ram-Prasad Sharma");
    assert_eq!(e.lesson, "2.1");
    assert_eq!(e.chapter, 2);
    assert_eq!(e.chapter_title, "Light");
    assert_eq!(e.lesson_title, "Mid-term Review");
    assert_eq!(e.subject, "Science");
    assert_eq!(e.syllabus, Syllabus::New);
    assert_eq!(e.class, 9);
    assert!(e.warnings.is_empty());
}

#[test]
fn dlc_field_order_is_chapter_then_lesson() {
    let e = dlc()
        .parse("Arjun Khatiwada - 1.10 - Factorization of Polynomials - Polynomials in Maths real 1.10 - Mathematics - OLD - 8 .mp4")
        .unwrap();
    assert_eq!(e.chapter, 1);
    assert_eq!(e.chapter_title, "Factorization of Polynomials");
    assert_eq!(e.lesson_title, "Polynomials in Maths real 1.10");
    assert_eq!(e.syllabus, Syllabus::Old);
}

#[test]
fn dlc_warnings() {
    let cases = [
        ("T - 1 - C - L - S - old - 8.mp4", ""),
        ("T - 1 - C - L - S - New - 8.mp4", ""),
        (
            "T - 1 - C - L - S - NEWW - 8.mp4",
            "syllabus \"NEWW\" is not OLD or NEW",
        ),
        ("T - 1 - C - L - S - NEW - 8 - x.mp4", "extra part"),
        ("T - 1 -  - L - S - NEW - 8.mp4", "chapter title is empty"),
        (" - 1 - C - L - S - NEW - 8.mp4", "teacher is empty"),
        ("T - 1 - C -  - S - NEW - 8.mp4", "lesson title is empty"),
        ("T - 1 - C - L -  - NEW - 8.mp4", "subject is empty"),
        ("T - 1 - C - L - S - OLD - 8.mp4", ""),
        ("Ram-P - 1 - C - L-x - S - NEW - 8.mp4", ""),
    ];
    for (name, want) in cases {
        let e = dlc().parse(name).unwrap_or_else(|r| panic!("{name}: {r}"));
        let joined = e.warnings.join("; ");
        if want.is_empty() {
            assert!(joined.is_empty(), "{name}: unexpected {joined}");
        } else {
            assert!(joined.contains(want), "{name}: {joined}");
        }
    }
}

#[test]
fn dlc_errors() {
    assert_eq!(dlc().parse("notes.txt"), Err(Rejection::NotVideo));
    assert_eq!(dlc().parse(".mp4"), Err(Rejection::NotVideo));
    let cases = [
        ("random video.mp4", "name does not match any of"),
        ("T - x - C - L - S - NEW - 8.mp4", "lesson number"),
        ("T - 1 - C - L - S - NEW - y.mp4", "class"),
        ("T - NaN - C - L - S - NEW - 8.mp4", "lesson number"),
    ];
    for (name, want) in cases {
        let m = skipped(dlc().parse(name));
        assert!(m.contains(want), "{name}: {m}");
    }
}

#[test]
fn dlc_syllabus_is_case_insensitive() {
    for (value, want) in [
        ("OLD", Syllabus::Old),
        ("old", Syllabus::Old),
        ("Old", Syllabus::Old),
        ("NEW", Syllabus::New),
        ("new", Syllabus::New),
        ("New", Syllabus::New),
        ("NEWW", Syllabus::New),
        ("", Syllabus::New),
    ] {
        let e = dlc()
            .parse(&format!("T - 1 - C - L - S - {value} - 8.mp4"))
            .unwrap();
        assert_eq!(e.syllabus, want, "{value}");
    }
}
