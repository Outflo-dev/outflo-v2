/* ==========================================================
   OUTFLŌ — BEGIN

   File: src/compositions/begin/BeginGuideMenu.tsx
   Scope: Compose Guide menu destinations and sign-out

   PROVENANCE

   Stamped UTC:
     2026-12-20T16:47:03.433Z

   Outflō Temporal Coordinate:
     850316037589061336052184195502

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     System UTC observation, millisecond resolution
     Rust Machine — verified source-stamping batch

   OWNERSHIP
   Outflō — Begin Guide Menu

   ========================================================== */

import { signOutAuthenticatedGuide } from "@/runtime/onboarding/access/sign-out/signOutAuthenticatedGuide";
import Link from "next/link";
import styles from "./BeginGuideMenu.module.css";

export default function BeginGuideMenu() {
    return (
        <details className={styles.menu}>
            <summary
                className={styles.trigger}
                aria-label="Open Guide menu"
            >
                <span className={styles.lines} aria-hidden="true">
                    <span />
                    <span />
                    <span />
                </span>
            </summary>

            <div className={styles.panel}>
                {process.env.NODE_ENV === "development" && (
                    <Link
                        href="/receiving"
                        className={styles.entry}
                    >
                        Receiving
                    </Link>
                )}

                <form action={signOutAuthenticatedGuide}>
                    <button type="submit" className={styles.entry}>
                        Sign Out
                    </button>
                </form>
            </div>
        </details>
    );
}
