# OUTFLŌ — THE MACHINE

## Human Time

Milestone: December 2, 2026

Human Time establishes international temporal
resolution, representation, verification and
diagnostics over the existing canonical Machine.

Abstract Time remains unchanged.

## Ownership

- Abstract Time owns canonical temporal coordinates
  and coordinate relationships.
- TAI resolution owns atomic-time projection.
- UTC reference data owns published correction values
  and the supported reference coverage.
- UTC resolution applies the reference model.
- Unix resolution owns supported Unix relationships.
- Calendar resolution owns calendar relationships.
- Civil resolution owns international local-time
  relationships.
- Localization owns human-readable representation.
- Verification recomputes temporal claims.
- Diagnostics observes execution without modifying
  canonical information.

External implementations provide scientific,
calendrical and international reference rules.
They do not own Outflō Abstract Time.

## Canonical Time

- Signed 128-bit temporal coordinate.
- Reference: 1958-01-01 00:00:00 TAI.
- Canonical unit: Outflōsecond.
- Existing Clock definition and implementation retained.
- Coordinate resolution is not observational accuracy.

## Supported temporal relationships

- Exact integer SI-nanosecond resolution.
- Fractional atomic-time projection.
- Explicit nearest-nanosecond projection.
- Modern UTC and historical UTC reference model.
- Positive leap-second preservation.
- Supported Unix millisecond resolution and recovery.
- Explicit rejection of unsupported reference coverage.
- International calendar conversion.
- Calendar day, week, month and year arithmetic.
- Signed calendar day differences.
- Explicit calendar overflow policy.
- Half-open calendar period boundaries.
- ISO week-date resolution.
- International civil-time projection and resolution.
- Explicit ambiguous and nonexistent local times.
- Localized temporal representations.
- Regional first-weekday conventions.
- Mathematical verification and execution diagnostics.

## Calendar configurations

1. ISO
2. Gregorian
3. Julian
4. Buddhist
5. Chinese
6. Dangi
7. Coptic
8. Ethiopian
9. Ethiopian Amete Alem
10. Hebrew
11. Indian
12. Hijri Tabular Type II Friday
13. Hijri Tabular Type II Thursday
14. Hijri Simulated Mecca
15. Hijri Umm al-Qura
16. Japanese
17. Persian
18. Republic of China

Calendar calculations use ICU4X 2.4.0.

Calendar calculation coverage is distinct from
atomic-time and UTC reference coverage.

## International civil time

Jiff 0.2.38
jiff-tzdb 0.1.10
Bundled IANA database: 2026f

598 timezone identifiers, including aliases.

The bundled reference is used instead of silently
depending on the host operating system's timezone
database.

Ambiguous local times preserve both candidates.
Nonexistent local times do not silently normalize.

Inserted UTC intervals retain explicit identity.

## Localization

ICU4X 2.4.0

Supports localized date and time representations,
regional first-weekday conventions, numbering
preferences and hour-cycle preferences.

Short, medium and long representation lengths.

21 representative locale configurations exercised
across three representation lengths.

ISO, Julian and simulated Mecca calendars retain
explicit numeric representations rather than
silently substituting a different calendar.

Inserted seconds also retain an explicit numeric
representation.

Localized text is not canonical serialization.
The original Instant and structured civil projection
remain available.

## UTC reference coverage

Reference version:
IERS-C72 / IANA-2026f

Historical UTC reference model begins:
1960-01-01

Modern Unix resolution begins:
1972-01-01

Current exclusive UTC reference coverage boundary:
2027-06-28 00:00:00 UTC

Unix milliseconds:
1814140800000

This boundary is an explicit conservative reference
policy, not a limitation of Abstract Time.

Reference maintenance is isolated from the
mathematical consumer in:

src/derivation/time/resolution/utc_tai/reference.rs

Reference updates currently require recompilation
and regression verification.

Continuous UTC is scheduled to take effect on
2027-05-20 under CGPM Resolution 5 (2026).

A future reference update must accommodate that
transition without redefining existing coordinates.

## Scientific and implementation references

US Naval Observatory:
https://maia.usno.navy.mil/ser7/tai-utc.dat

IERS Bulletin C72:
https://datacenter.iers.org/data/html/bulletinc-072.html

ERFA historical reference model:
https://github.com/liberfa/erfa/blob/master/src/dat.c

IANA timezone database:
https://www.iana.org/time-zones/releases/2026f

IANA leap-second reference:
https://sources.debian.org/src/tzdata/2026f-1/leap-seconds.list

CGPM Resolution 5 (2026):
https://www.bipm.org/en/cgpm-2026/resolution-5

ICU4X:
https://icu4x.unicode.org/

Jiff:
https://github.com/BurntSushi/jiff

## Independent core

International dependencies are feature-gated:

- human-calendar
- human-civil
- human-localization

The default configuration includes Human Time.

The independent core remains operational with:

    cargo test --no-default-features

Independent core dependency count: zero.

## Verification evidence

Release regression: 82 passing tests.
Independent core regression: 58 passing tests.

Additional exercised cases include:

- 6,588 international calendar arithmetic cases.
- 10,764 civil-calendar recovery combinations.
- 598 international leap-second recoveries.
- 63 locale and formatting-length combinations.

These are exercised cases, not claims of exhaustive
scientific accuracy for every historical date,
locale, clock or reference implementation.

## Live composition receipt

December 2, 2026, 05:10:39.724 UTC

Original Unix milliseconds:
1796188239724

Original information:
6c 77 29 35 a2 01 00 00

Emission identity:
1

Canonical Abstract Time coordinate:
849692120499114493029434420618

TAI nanoseconds relative to Machine reference:
2174879476724000000

UTC Modified Julian Date:
61376

UTC clock nanoseconds of day:
18639724000000

Persisted record:
72 bytes

Original information:
8 bytes

Provenance:
48 bytes

Record header:
16 bytes

International recoveries:
10764

Live verified representations:
13

Original information recovery:
PASS

Original provenance recovery:
PASS

Persisted information unchanged:
PASS

Canonical Clock integrity:
PASS

Composition elapsed:
43.5581 milliseconds

Complete live execution:
63.0902 milliseconds

Peak process working set:
6705152 bytes

These are observed measurements from one release
execution on the development machine, not universal
performance guarantees.

Original observation and execution receipt were
preserved locally outside the repository.

## Reproduction

From the Machine directory, supply a new file path:

    cargo run --locked --release --example human_time -- observation.bin

The example captures an actual system-clock reading,
admits and persists the original bytes, reopens the
record, resolves the recovered temporal observation,
exercises international representations and verifies
the resulting claims.

The example refuses to overwrite existing evidence.

## Boundaries

- Operating system clock accuracy and authenticity
  are not established by mathematical verification.
- Arbitrary Abstract Time coordinates may require
  explicit projection rounding.
- Historical UTC is a published reference model,
  not proof of historical nanosecond accuracy.
- Historical timezone and calendar accuracy depends
  on the selected reference implementations.
- Calendar models use their supported civil-day
  conventions, not every religious or astronomical
  day-boundary convention.
- Localized output is not lossless serialization.
- Locale fallback and all possible localization
  configurations have not been exhaustively tested.
- Calendar periods are not fixed SI durations.
- Reference data maintenance is not yet automated.
- Verification demonstrates consistency under the
  selected reference rules, not independent
  authentication of an emitter.

## Completion

Human Time is delivered as native Machine capability.

No application UI dependency.
No network service dependency during derivation.
No changes to canonical Abstract Time.
No duplicate persistence of derived representations.

Store reality once.
Derive everything else.
