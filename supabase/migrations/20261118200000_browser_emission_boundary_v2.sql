-- OUTFLO — BROWSER EMISSION BOUNDARY V2
-- Preserve historical Browser Emissions.
-- Establish the four-column native Browser Emission record.
-- Admission remains unchanged.

alter table public.emissions_browser_source_data
  rename to emissions_browser_source_data_legacy_v1;

create table public.emissions_browser_source_data (
  emission_id uuid primary key,

  emitted_at timestamptz not null
    default clock_timestamp(),

  method text not null,

  params jsonb not null
);

alter table public.emissions_browser_source_data
  enable row level security;

revoke all on public.emissions_browser_source_data
  from public, anon, authenticated, service_role;

grant select, insert
  on public.emissions_browser_source_data
  to service_role;
