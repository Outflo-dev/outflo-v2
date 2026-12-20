/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/main.rs
   Scope: Receiving terminal orchestration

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
   Outflō — Receiving Terminal

   ========================================================== */

mod record;
mod observe;
mod start;
mod stop;
mod read;
mod population;
mod interval;
mod human;
mod list;
mod model;
mod json;
mod action;
mod instrument;
mod transfer;

use std::io;
use std::path::Path;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    match args.as_slice() {
        [_, command, path] if command == "emissions" => {
            transfer::export(Path::new(path))
        }

        [_, command, path, input] if command == "restore" => {
            transfer::restore(
                Path::new(path),
                Path::new(input),
            )
        }

        [_, command, path] if command == "start" => {
            start::participate(Path::new(path))?.terminal()
        }

        [_, command, path] if command == "start-json" => {
            start::participate(Path::new(path))?.json()
        }

        [_, command, path, timezone, locale]
            if command == "json" =>
        {
            json::execute(
                Path::new(path),
                timezone,
                locale,
            )
        }

        [_, command, path, timezone, locale]
            if command == "list" =>
        {
            list::execute(
                Path::new(path),
                timezone,
                locale,
            )
        }

        [_, command, path, identity, timezone, locale]
            if command == "human" =>
        {
            let identity = identity.parse::<u64>()
                .map_err(io::Error::other)?;

            human::execute(
                Path::new(path),
                identity,
                timezone,
                locale,
            )
        }

        [_, command, path, identity] => {
            let identity = identity.parse::<u64>()
                .map_err(io::Error::other)?;

            let path = Path::new(path);

            match command.as_str() {
                "stop" => stop::participate(path, identity)?.terminal(),
                "stop-json" => stop::participate(path, identity)?.json(),
                "instrument" => instrument::execute(path, identity),
                "read" => read::execute(path, identity),
                "interval" => interval::execute(path, identity),
                _ => Err(io::Error::other("Unknown command")),
            }
        }

        _ => Err(io::Error::other(
            "Usage: start/start-json <log> | stop/stop-json/read/interval/instrument <log> <identity> | human <log> <identity> <timezone> <locale> | list/json <log> <timezone> <locale> | emissions <log> | restore <log> <input>"
        )),
    }
}
