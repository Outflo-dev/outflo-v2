-- OUTFLO — BROWSER ADMISSION / EMISSION RELATIONSHIP V2
-- Connect active Admission to active Emission.
-- Preserve existing records.

do $$
declare
  existing_fk record;
begin
  for existing_fk in
    select conname
    from pg_constraint
    where conrelid = 'public.admissions_browser'::regclass
      and contype = 'f'
  loop
    execute format(
      'alter table public.admissions_browser drop constraint %I',
      existing_fk.conname
    );
  end loop;
end
$$;

alter table public.admissions_browser
  add constraint admissions_browser_emission_id_fkey
  foreign key (emission_id)
  references public.emissions_browser_source_data(emission_id)
  not valid;
