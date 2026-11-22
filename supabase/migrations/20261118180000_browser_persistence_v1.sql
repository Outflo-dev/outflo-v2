-- OUTFLO — BROWSER PERSISTENCE V1
--
-- Emission preserves original browser evidence.
-- Admission owns occurrence identity and coordinate.
-- Machine owns canonical temporal mathematics.

create table public.emissions_browser_source_data (
  emission_id uuid primary key,

  source_bytes bytea not null
    check (octet_length(source_bytes) > 0)
);

alter table public.emissions_browser_source_data
  enable row level security;

revoke all on public.emissions_browser_source_data
  from public, anon, authenticated, service_role;

grant select, insert
  on public.emissions_browser_source_data
  to service_role;


create table public.admissions_browser (
  admission_id uuid primary key
    default gen_random_uuid(),

  emission_id uuid not null unique
    references public.emissions_browser_source_data(emission_id),

  source text not null
    check (length(trim(source)) > 0),

  coordinate numeric not null
    check (coordinate = trunc(coordinate))
    check (
      coordinate >= -170141183460469231731687303715884105728
      and
      coordinate <= 170141183460469231731687303715884105727
    ),

  provided_timestamp text not null
    check (length(trim(provided_timestamp)) > 0),

  calibration jsonb not null,

  database_observed_at timestamptz not null
    default clock_timestamp()
);

alter table public.admissions_browser
  enable row level security;

revoke all on public.admissions_browser
  from public, anon, authenticated, service_role;

grant select, insert
  on public.admissions_browser
  to service_role;
