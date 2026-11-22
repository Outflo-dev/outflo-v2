-- ==========================================================
-- OUTFLO — WIND PERSISTENCE V1
--
-- Emission preserves original evidence.
-- Admission owns the Machine coordinate.
-- Database observes its own write.
-- Machine owns all canonical temporal mathematics.
-- ==========================================================


-- TABLE 1: WIND EMISSIONS

create table public.emissions_wind_source_data (

  emission_id uuid primary key,

  source_bytes bytea not null
    check (octet_length(source_bytes) > 0)

);

alter table public.emissions_wind_source_data
  enable row level security;

revoke all on public.emissions_wind_source_data
  from public, anon, authenticated, service_role;

grant select, insert
  on public.emissions_wind_source_data
  to service_role;

comment on table public.emissions_wind_source_data is
  'Original Wind evidence. No Admission identity or canonical temporal mathematics.';


-- TABLE 2: WIND ADMISSIONS

create table public.admissions_wind (

  admission_id uuid primary key
    default gen_random_uuid(),

  emission_id uuid not null unique
    references public.emissions_wind_source_data(emission_id),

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

  database_observed_at timestamptz not null
    default clock_timestamp()

);

alter table public.admissions_wind
  enable row level security;

revoke all on public.admissions_wind
  from public, anon, authenticated, service_role;

grant select, insert
  on public.admissions_wind
  to service_role;

comment on table public.admissions_wind is
  'Canonical Wind Admissions. Database write observation is available for subsequent Admission.';

