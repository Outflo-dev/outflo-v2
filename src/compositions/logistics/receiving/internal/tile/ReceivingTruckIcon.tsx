/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/tile/ReceivingTruckIcon.tsx
   Scope: Receiving truck icon geometry

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:35:59.060Z

   Outflō Temporal Coordinate:
     850315778028699847571940998897

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Receiving Truck Icon

   ========================================================== */

type Props = {
    size?: number;
};

export default function ReceivingTruckIcon({
    size = 36,
}: Props) {
    return (
        <svg
            viewBox="0 0 36 36"
            width={size}
            height={size}
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinecap="butt"
            strokeLinejoin="miter"
            aria-hidden="true"
        >
            <path d="M3 9H21V25H3Z" />
            <path d="M21 15H28L33 20V25H21Z" />
            <circle cx="10" cy="26" r="3" />
            <circle cx="27" cy="26" r="3" />
        </svg>
    );
}
