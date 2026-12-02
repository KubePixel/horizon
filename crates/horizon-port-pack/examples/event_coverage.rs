//! How Horizon answers every NeoForge event in a list: one name per line (`ChunkDataEvent.Load`,
//! optionally followed by a tab and anything else). Prints `name<TAB>status<TAB>detail`.
//! `cargo run -p horizon-port-pack --example event_coverage -- events.txt`
use horizon_port_pack::events::{CATALOG, Catalog, Status};

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: event_coverage <names.txt>");
    let catalog = Catalog::parse(CATALOG).unwrap();
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let name = line.split('\t').next().unwrap_or_default().trim();
        if name.is_empty() {
            continue;
        }
        let (status, _) = catalog.status(name);
        let (kind, detail) = match status {
            Status::Hooked(h) => ("hook", h.join(", ")),
            Status::Phase(h) => ("phase", h.join(", ")),
            Status::Noted(h) => ("not-quite", h.join(", ")),
            Status::Data(d) => ("data", d.join(", ")),
            Status::Api(a) => ("api", a),
            Status::Loading(l) => ("loading", l),
            Status::Unhooked(u) => ("unhooked", u),
            Status::Missing => ("missing", String::new()),
        };
        println!("{name}\t{kind}\t{detail}");
    }
}
