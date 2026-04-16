use miette::{Severity, miette};
use owo_colors::OwoColorize;

#[derive(Default)]
pub struct PanicHookArgs {
    pub url: Option<String>,
}

pub fn install(args: PanicHookArgs) {
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::capture();
        let bt = btparse::deserialize(&bt);
        if let Some(payload) = info.payload_as_str() {
            let report = miette!(
                severity = Severity::Error,
                url = args.url.as_deref().unwrap_or_default(),
                "{}",
                payload
            );
            let report = match info.location() {
                Some(loc) => report.wrap_err(miette!("panicked at {loc}")),
                None => report,
            };
            println!("The application panicked (crashed): \n\n{:?}", report);
            println!("Stack Backtrace: ");
            if let Ok(bt) = bt {
                for frame in &bt.frames {
                    let err = miette!("{}", frame.function);
                    let err = match frame.line.zip(frame.file.as_ref()) {
                        Some((line, file)) => {
                            let s = format!("at {}:{}", file, line);
                            miette!("{}", s.dimmed()).wrap_err(err)
                        }
                        None => err,
                    };
                    print!("{err:?}")
                }
            }
        }
    }));
}

#[cfg(test)]
#[test]
#[should_panic]
fn test_default() {
    install(PanicHookArgs::default());
    #[allow(unconditional_panic)]
    let _ = 5 / 0;
}
