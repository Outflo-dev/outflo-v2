-- OUTFLO — BROWSER ADMISSION BOUNDARY V2
-- Preserve historical Browser admissions without alteration.
-- Establish the four-field Browser Admission contract.

alter table public.admissions_browser
  rename to admissions_browser_legacy_v1;

create table public.admissions_browser (
  admission_id uuid primary key default gen_random_uuid(),

  received_at timestamptz not null,

  source text not null
    check (length(trim(source)) > 0),

  emission_id uuid not null unique
    references public.emissions_browser_source_data(emission_id)
);

alter table public.admissions_browser
  enable row level security;

revoke all on public.admissions_browser
  from public, anon, authenticated, service_role;

grant select, insert
  on public.admissions_browser
  to service_role;
