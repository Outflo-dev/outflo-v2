/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: supabase/migrations/20261220182303_admission_logistics_receiving_v1.sql
   Scope: Durable admission of Logistics Receiving emissions

   PROVENANCE

   Stamped UTC:
     2026-12-20T18:23:03.937Z

   Outflō Temporal Coordinate:
     850318288129797633036551192679

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Cloud Persistence

   ========================================================== */

begin;

create table public.admission_logistics_receiving (
    admission_id numeric(20, 0) primary key,

    provenance bytea not null,

    information bytea not null,

    constraint admission_logistics_receiving_identity
        check (
            admission_id >= 1
            and admission_id <= 18446744073709551615
        )
);

comment on table public.admission_logistics_receiving is
    'Admitted Machine information within Logistics Receiving.';

alter table public.admission_logistics_receiving
    enable row level security;

revoke all on table public.admission_logistics_receiving
    from public, anon, authenticated, service_role;

grant select, insert
    on table public.admission_logistics_receiving
    to service_role;

commit;
