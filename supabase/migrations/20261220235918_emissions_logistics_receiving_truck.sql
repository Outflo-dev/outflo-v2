/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: supabase/migrations/20261220235918_emissions_logistics_receiving_truck.sql

   PROVENANCE
   Stamped UTC:
     2026-12-20T23:59:18.752Z

   Outflō Temporal Coordinate:
     850326170121200599763883047697

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Truck Persistence

   ========================================================== */

begin;

create table public.emissions_logistics_receiving_truck (
    emission_id numeric(20, 0) primary key
        references public.admission_logistics_receiving(admission_id),

    information bytea not null,

    constraint receiving_truck_emission_not_empty
        check (octet_length(information) > 0)
);

comment on table public.emissions_logistics_receiving_truck is
    'Immutable finalized truck emissions produced by Receiving Close.';

alter table public.emissions_logistics_receiving_truck
    enable row level security;

revoke all on table public.emissions_logistics_receiving_truck
    from public, anon, authenticated, service_role;

grant select on table public.emissions_logistics_receiving_truck
    to service_role;

create function public.commit_receiving_v2(
    p_admission_id numeric,
    p_provenance bytea,
    p_information bytea,
    p_truck_information bytea
)
returns void
language plpgsql
security definer
set search_path = ''
as $function$
declare
    expected numeric;
begin
    -- Serialize cloud admissions across runtime instances.
    lock table public.admission_logistics_receiving
        in share row exclusive mode;

    select coalesce(max(admission_id), 0) + 1
        into expected
        from public.admission_logistics_receiving;

    if p_admission_id is distinct from expected then
        raise exception 'Receiving admission sequence changed'
            using errcode = '40001';
    end if;

    insert into public.admission_logistics_receiving (
        admission_id, provenance, information
    )
    values (
        p_admission_id, p_provenance, p_information
    );

    if p_truck_information is not null then
        insert into public.emissions_logistics_receiving_truck (
            emission_id, information
        )
        values (
            p_admission_id, p_truck_information
        );
    end if;
end;
$function$;

revoke all on function public.commit_receiving_v2(
    numeric, bytea, bytea, bytea
) from public, anon, authenticated;

grant execute on function public.commit_receiving_v2(
    numeric, bytea, bytea, bytea
) to service_role;

commit;
