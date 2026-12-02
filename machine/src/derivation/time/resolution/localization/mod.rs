// OUTFLŌ — THE MACHINE
// Owner: International temporal representation
//
// ICU4X 2.4.0
// https://icu4x.unicode.org/
//
// Representation does not own canonical Time.
// The original Instant and structured civil projection
// remain available independently of formatted text.

use icu_calendar::{
    Date,
    cal::AnyCalendarKind,
    week::WeekInformation,
};

use icu_datetime::{
    DateTimeFormatter,
    fieldsets::YMDT,
    input::{DateTime, Time},
};

use icu_locale_core::Locale;

use super::super::Instant;

use super::calendar::{
    CalendarKind,
    CalendarError,
    calendar_date_to_mjd,
    calendar_date_from_mjd,
};

use super::calendar::arithmetic::{
    CalendarPeriod,
    calendar_week_period,
};

use super::civil::{
    CivilProjection,
    CivilError,
    project_civil_nearest_nanosecond,
};

const SECOND_NS: u64 = 1_000_000_000;

pub const LOCALIZATION_IMPLEMENTATION: &str =
    "ICU4X 2.4.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepresentationLength {
    Short,
    Medium,
    Long,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepresentationKind {
    Localized,
    NumericUnsupportedCalendar,
    NumericInsertedSecond,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizedTime {
    pub instant: Instant,
    pub civil: CivilProjection,
    pub locale: String,
    pub length: RepresentationLength,
    pub representation_kind: RepresentationKind,
    pub text: String,
    pub first_weekday_iso: u8,
    pub week: CalendarPeriod,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalizationError {
    InvalidLocale,
    WeekDataUnavailable,
    FormatterUnavailable,
    CalendarSubstitution,
    InvalidFormatterInput,
    Calendar(CalendarError),
    Civil(CivilError),
}

impl From<CalendarError> for LocalizationError {
    fn from(error: CalendarError) -> Self {
        Self::Calendar(error)
    }
}

impl From<CivilError> for LocalizationError {
    fn from(error: CivilError) -> Self {
        Self::Civil(error)
    }
}

/// Formatter availability is separate from the
/// Machine's calendar calculation capability.
fn formatter_calendar(
    calendar: CalendarKind,
) -> Option<AnyCalendarKind> {
    use CalendarKind::*;

    Some(match calendar {
        Gregorian => AnyCalendarKind::Gregorian,
        Buddhist => AnyCalendarKind::Buddhist,
        Chinese => AnyCalendarKind::Chinese,
        Dangi => AnyCalendarKind::Dangi,
        Coptic => AnyCalendarKind::Coptic,
        Ethiopian => AnyCalendarKind::Ethiopian,

        EthiopianAmeteAlem =>
            AnyCalendarKind::EthiopianAmeteAlem,

        Hebrew => AnyCalendarKind::Hebrew,
        Indian => AnyCalendarKind::Indian,

        HijriTabularTypeIIFriday =>
            AnyCalendarKind::HijriTabularTypeIIFriday,

        HijriTabularTypeIIThursday =>
            AnyCalendarKind::HijriTabularTypeIIThursday,

        HijriUmmAlQura =>
            AnyCalendarKind::HijriUmmAlQura,

        Japanese => AnyCalendarKind::Japanese,
        Persian => AnyCalendarKind::Persian,
        Roc => AnyCalendarKind::Roc,

        Iso | Julian | HijriSimulatedMecca => {
            return None;
        }
    })
}

/// Regional convention, not canonical calendar math.
/// Monday = 1, Sunday = 7.
pub fn locale_first_weekday(
    locale_name: &str,
) -> Result<u8, LocalizationError> {
    let locale = Locale::try_from_str(locale_name)
        .map_err(|_| LocalizationError::InvalidLocale)?;

    let week = WeekInformation::try_new(locale.into())
        .map_err(|_| {
            LocalizationError::WeekDataUnavailable
        })?;

    Ok(week.first_weekday as u8)
}

/// Explicit nonlocalized representation.
/// Never substitutes the requested calendar.
///
/// Insertions retain their separate identity even
/// when a historical offset is not minute-aligned.
fn numeric_representation(
    civil: &CivilProjection,
) -> String {
    let clock = civil.clock;
    let date = clock.date;

    let ns = clock.nanosecond_of_day;
    let seconds = ns / SECOND_NS;

    let hour = seconds / 3600;
    let minute = (seconds / 60) % 60;
    let second = seconds % 60;
    let fraction = ns % SECOND_NS;

    let leap_month = if date.leap_month {
        "L"
    } else {
        ""
    };

    let insertion = if clock.inserted_second {
        " [inserted second]"
    } else {
        ""
    };

    let displayed_second =
        if clock.inserted_second && second == 59 {
            60
        } else {
            second
        };

    format!(
        "{:?} {}-{:02}{}-{:02} \
         {:02}:{:02}:{:02}.{:09}{}",
        date.calendar,
        date.extended_year,
        date.month_number,
        leap_month,
        date.day,
        hour,
        minute,
        displayed_second,
        fraction,
        insertion,
    )
}

/// Derive a human representation without replacing
/// the canonical Instant or structured clock.
///
/// Localized strings are not lossless temporal
/// serialization. The structured projection is
/// retained for exact supported-precision recovery.
pub fn localize_instant(
    instant: Instant,
    calendar: CalendarKind,
    timezone: &str,
    locale_name: &str,
    length: RepresentationLength,
) -> Result<LocalizedTime, LocalizationError> {
    let locale = Locale::try_from_str(locale_name)
        .map_err(|_| LocalizationError::InvalidLocale)?;

    let civil = project_civil_nearest_nanosecond(
        instant,
        calendar,
        timezone,
    )?;

    let first_weekday_iso =
        locale_first_weekday(locale_name)?;

    let week = calendar_week_period(
        civil.clock.date,
        first_weekday_iso,
    )?;

    let (representation_kind, text) =
        if civil.clock.inserted_second {
            (
                RepresentationKind::NumericInsertedSecond,
                numeric_representation(&civil),
            )
        } else if let Some(expected) =
            formatter_calendar(calendar)
        {
            let mjd =
                calendar_date_to_mjd(civil.clock.date)?;

            let iso = calendar_date_from_mjd(
                mjd,
                CalendarKind::Iso,
            )?;

            let ns = civil.clock.nanosecond_of_day;
            let seconds = ns / SECOND_NS;

            let input = DateTime {
                date: Date::try_new_iso(
                    iso.extended_year,
                    iso.month_number,
                    iso.day,
                ).map_err(|_| {
                    LocalizationError::InvalidFormatterInput
                })?,

                time: Time::try_new(
                    (seconds / 3600) as u8,
                    ((seconds / 60) % 60) as u8,
                    (seconds % 60) as u8,
                    (ns % SECOND_NS) as u32,
                ).map_err(|_| {
                    LocalizationError::InvalidFormatterInput
                })?,
            };

            let fields = match length {
                RepresentationLength::Short =>
                    YMDT::short(),

                RepresentationLength::Medium =>
                    YMDT::medium(),

                RepresentationLength::Long =>
                    YMDT::long(),
            };

            let formatter = DateTimeFormatter::try_new(
                locale.into(),
                fields,
            ).map_err(|_| {
                LocalizationError::FormatterUnavailable
            })?;

            if formatter.calendar().kind() != expected {
                return Err(
                    LocalizationError::CalendarSubstitution
                );
            }

            (
                RepresentationKind::Localized,
                formatter.format(&input).to_string(),
            )
        } else {
            (
                RepresentationKind::NumericUnsupportedCalendar,
                numeric_representation(&civil),
            )
        };

    Ok(LocalizedTime {
        instant,
        civil,
        locale: locale_name.to_owned(),
        length,
        representation_kind,
        text,
        first_weekday_iso,
        week,
    })
}
