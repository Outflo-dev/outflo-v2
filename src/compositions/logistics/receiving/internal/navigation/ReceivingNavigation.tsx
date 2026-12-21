/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: src/compositions/logistics/receiving/internal/navigation/ReceivingNavigation.tsx
   Scope: Navigate receiving capabilities

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:48:18.328Z

   Outflō Temporal Coordinate:
     850327318568547470965451104953

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

   OWNERSHIP
   Outflō — Receiving Navigation

   ========================================================== */

import Link from "next/link";
import styles from "./ReceivingNavigation.module.css";

type Destination = "receiving" | "derivations" | "inference";

const destinations: {
    id: Destination;
    label: string;
    href: string;
}[] = [
    { id: "receiving", label: "Receiving", href: "/receiving" },
    { id: "derivations", label: "Derivations", href: "/receiving/derivations" },
    { id: "inference", label: "Inference", href: "/receiving/inference" },
];

export default function ReceivingNavigation(
    { current }: { current: Destination }
) {
    return (
        <nav className={styles.navigation} aria-label="Receiving">
            {destinations.map(item => (
                <Link
                    key={item.id}
                    href={item.href}
                    aria-current={current === item.id ? "page" : undefined}
                    className={styles.link}
                >
                    {item.label}
                </Link>
            ))}
        </nav>
    );
}
