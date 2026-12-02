#![cfg(feature = "human-localization")]

use outflo::derivation::time::Instant;

use outflo::derivation::time::resolution::{
    calendar::*,
    civil::*,
    localization::*,
    utc::{UtcClockTime, resolve_utc_clock},
    unix::resolve_unix_milliseconds,
};

fn observation() -> Instant {
    let instant = resolve_unix_milliseconds(
        1_796_185_949_704
    ).unwrap();

    assert_eq!(
        instant.coordinate(),
        849_691_225_823_354_015_331_625_320_776
    );

    instant
}

fn recover(result: &LocalizedTime) {
    let recovered = resolve_civil_clock(
        result.civil.clock,
        &result.civil.timezone,
    ).unwrap();

    match recovered {
        CivilResolution::Unique(instant) => {
            assert_eq!(instant, result.instant);
        }

        CivilResolution::Ambiguous {
            earlier,
            later,
        } => {
            assert!(
                earlier == result.instant ||
                later == result.instant
            );
        }

        CivilResolution::Nonexistent => {
            panic!("Representation failed recovery");
        }
    }
}

#[test]
fn exercises_international_representations() {
    use CalendarKind::*;

    let cases = [
        ("en-US-u-ca-gregory-hc-h12",
            "America/New_York", Gregorian),

        ("en-GB-u-ca-gregory-hc-h23",
            "Europe/London", Gregorian),

        ("fr-FR-u-ca-gregory",
            "Europe/Paris", Gregorian),

        ("de-DE-u-ca-gregory",
            "Europe/Berlin", Gregorian),

        ("es-MX-u-ca-gregory",
            "America/Mexico_City", Gregorian),

        ("pt-BR-u-ca-gregory",
            "America/Sao_Paulo", Gregorian),

        ("ru-RU-u-ca-gregory",
            "Europe/Moscow", Gregorian),

        ("ja-JP-u-ca-japanese",
            "Asia/Tokyo", Japanese),

        ("zh-CN-u-ca-chinese",
            "Asia/Shanghai", Chinese),

        ("ko-KR-u-ca-dangi",
            "Asia/Seoul", Dangi),

        ("th-TH-u-ca-buddhist-nu-thai",
            "Asia/Bangkok", Buddhist),

        ("he-IL-u-ca-hebrew",
            "Asia/Jerusalem", Hebrew),

        ("fa-IR-u-ca-persian-nu-arabext",
            "Asia/Tehran", Persian),

        ("hi-IN-u-ca-indian-nu-deva",
            "Asia/Kolkata", Indian),

        ("ar-SA-u-ca-islamic-umalqura-nu-arab",
            "Asia/Riyadh", HijriUmmAlQura),

        ("am-ET-u-ca-ethiopic",
            "Africa/Addis_Ababa", Ethiopian),

        ("am-ET-u-ca-ethioaa",
            "Africa/Addis_Ababa", EthiopianAmeteAlem),

        ("zh-TW-u-ca-roc",
            "Asia/Taipei", Roc),

        ("ar-EG-u-ca-coptic",
            "Africa/Cairo", Coptic),

        ("ar-u-ca-islamic-civil",
            "UTC", HijriTabularTypeIIFriday),

        ("ar-u-ca-islamic-tbla",
            "UTC", HijriTabularTypeIIThursday),
    ];

    let instant = observation();
    let mut count = 0;

    for (locale, zone, calendar) in cases {
        for length in [
            RepresentationLength::Short,
            RepresentationLength::Medium,
            RepresentationLength::Long,
        ] {
            let result = localize_instant(
                instant,
                calendar,
                zone,
                locale,
                length,
            ).unwrap();

            assert_eq!(result.instant, instant);
            assert_eq!(result.civil.clock.date.calendar, calendar);

            assert_eq!(
                result.representation_kind,
                RepresentationKind::Localized
            );

            assert!(!result.text.is_empty());
            assert_eq!(result.week.days(), 7);

            recover(&result);

            count += 1;
        }
    }

    assert_eq!(count, 63);

    println!("International representations: {}", count);
}

#[test]
fn verifies_regional_week_conventions() {
    assert_eq!(locale_first_weekday("en-US"), Ok(7));
    assert_eq!(locale_first_weekday("en-GB"), Ok(1));
    assert_eq!(locale_first_weekday("de-DE"), Ok(1));
    assert_eq!(locale_first_weekday("fa-IR"), Ok(6));
    assert_eq!(locale_first_weekday("ar-EG"), Ok(6));
}

#[test]
fn verifies_hour_cycles_and_numbering() {
    let instant = observation();

    let american = localize_instant(
        instant,
        CalendarKind::Gregorian,
        "America/New_York",
        "en-US-u-ca-gregory-hc-h12",
        RepresentationLength::Medium,
    ).unwrap();

    assert!(american.text.contains("11:32:29"));
    assert!(american.text.contains("PM"));

    let british = localize_instant(
        instant,
        CalendarKind::Gregorian,
        "Europe/London",
        "en-GB-u-ca-gregory-hc-h23",
        RepresentationLength::Medium,
    ).unwrap();

    assert!(british.text.contains("04:32:29"));

    let thai = localize_instant(
        instant,
        CalendarKind::Buddhist,
        "Asia/Bangkok",
        "th-TH-u-ca-buddhist-nu-thai",
        RepresentationLength::Medium,
    ).unwrap();

    assert!(thai.text.contains("๒๕๖๙"));

    let indian = localize_instant(
        instant,
        CalendarKind::Indian,
        "Asia/Kolkata",
        "hi-IN-u-ca-indian-nu-deva",
        RepresentationLength::Medium,
    ).unwrap();

    assert!(indian.text.contains("१९४८"));
}

#[test]
fn explicitly_preserves_unformatted_calendars() {
    for calendar in [
        CalendarKind::Iso,
        CalendarKind::Julian,
        CalendarKind::HijriSimulatedMecca,
    ] {
        let result = localize_instant(
            observation(),
            calendar,
            "UTC",
            "en-US",
            RepresentationLength::Medium,
        ).unwrap();

        assert_eq!(
            result.representation_kind,
            RepresentationKind::NumericUnsupportedCalendar
        );

        assert_eq!(
            result.civil.clock.date.calendar,
            calendar
        );

        assert!(!result.text.is_empty());

        recover(&result);

        println!("{}", result.text);
    }
}

#[test]
fn preserves_inserted_seconds_in_representation() {
    let instant = resolve_utc_clock(UtcClockTime {
        mjd: 57_753,
        clock_nanosecond_of_day: 86_400_123_456_789,
    }).unwrap();

    for &calendar in SUPPORTED_CALENDARS {
        let result = localize_instant(
            instant,
            calendar,
            "Asia/Tokyo",
            "en-US",
            RepresentationLength::Medium,
        ).unwrap();

        assert_eq!(
            result.representation_kind,
            RepresentationKind::NumericInsertedSecond
        );

        assert!(result.civil.clock.inserted_second);

        assert!(
            result.text.contains("08:59:60.123456789")
        );

        recover(&result);
    }
}

#[test]
fn rejects_invalid_locale_and_calendar_substitution() {
    let instant = observation();

    assert_eq!(
        localize_instant(
            instant,
            CalendarKind::Gregorian,
            "UTC",
            "!",
            RepresentationLength::Medium,
        ),
        Err(LocalizationError::InvalidLocale)
    );

    assert_eq!(
        localize_instant(
            instant,
            CalendarKind::Japanese,
            "UTC",
            "en-US-u-ca-gregory",
            RepresentationLength::Medium,
        ),
        Err(LocalizationError::CalendarSubstitution)
    );
}
