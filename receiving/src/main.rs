/* ==========================================================
   OUTFLŌ — LOGISTICS / RECEIVING

   File: receiving/src/main.rs

   PROVENANCE
   Stamped UTC:
     2026-12-21T00:41:59.125Z

   Outflō Temporal Coordinate:
     850327170419739862112933526902

   Reference:
     1958-01-01 00:00:00 TAI

   Source:
     Outflō Clock Definition v1
     Rust Machine — verified source observation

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
mod create;
mod close;
mod emission;
mod derivation;

use std::io;
use std::path::Path;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    match args.as_slice() {
        [_, command, path, input]
            if command == "verify-truck-emissions" =>
        {
            emission::verify(
                Path::new(path),
                Path::new(input),
            )
        }

        [_, command, path] if command == "emissions" => {
            transfer::export(Path::new(path))
        }

        [_, command, path, input] if command == "restore" => {
            transfer::restore(
                Path::new(path),
                Path::new(input),
            )
        }

        [_, command, path, reference]
            if command == "create-json" =>
        {
            create::participate(Path::new(path), reference)?.json()
        }

        [_, command, path, timezone, locale]
            if command == "derivations" =>
        {
            derivation::execute(
                Path::new(path),
                timezone,
                locale,
            )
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
                "start" | "start-json" =>
                    start::participate(path, identity)?.json(),
                "close" | "close-json" =>
                    close::participate(path, identity)?.json(),
                "stop" => stop::participate(path, identity)?.terminal(),
                "stop-json" => stop::participate(path, identity)?.json(),
                "instrument" => instrument::execute(path, identity),
                "read" => read::execute(path, identity),
                "interval" => interval::execute(path, identity),
                _ => Err(io::Error::other("Unknown command")),
            }
        }

        _ => Err(io::Error::other(
            "Usage: create-json <log> <reference> | start-json/stop-json/close-json/instrument/read <log> <identity> | json <log> <timezone> <locale> | derivations <log> <timezone> <locale> | emissions <log> | restore <log> <input>"
        )),
    }
}
