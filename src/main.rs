fn main() -> eframe::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut screenshot = None;
    while let Some(a) = args.next() {
        if a == "--screenshot" {
            screenshot = args.next();
        }
    }
    theokratische_notizen::run(screenshot)
}
