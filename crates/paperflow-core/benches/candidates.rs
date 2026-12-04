use std::hint::black_box;
use std::time::{Duration, Instant};

const ITERATIONS: usize = 50;

fn measure(mut run: impl FnMut() -> usize) -> (Duration, usize) {
    let started = Instant::now();
    let mut output_bytes = 0;

    for _ in 0..ITERATIONS {
        output_bytes = black_box(run());
    }

    (started.elapsed() / ITERATIONS as u32, output_bytes)
}

fn main() {
    let fixtures: [(&str, &[u8]); 2] = [
        (
            "basic",
            include_bytes!("../../../tests/fixtures/layout-basic.pdf"),
        ),
        (
            "multipage",
            include_bytes!("../../../tests/fixtures/multipage.pdf"),
        ),
    ];

    println!(
        "PaperFlow PDF backend microbenchmark ({ITERATIONS} iterations per fixture)"
    );
    println!("Times include opening and extracting the PDF; compare on the same machine.");

    for (name, bytes) in fixtures {
        let (structured_time, structured_bytes) = measure(|| {
            let pdf = pdfplumber::Pdf::open_bytes(black_box(bytes), None)
                .expect("pdfplumber fixture parse");
            let mut output_len = 0;

            for page in pdf.pages() {
                output_len += page
                    .expect("page parse")
                    .extract_text(&pdfplumber::TextOptions::default())
                    .len();
            }

            output_len
        });

        let (text_time, text_bytes) = measure(|| {
            pdf_extract::extract_text_from_mem(black_box(bytes))
                .expect("pdf-extract fixture parse")
                .len()
        });

        println!(
            "{name}: pdfplumber={:.3} ms/iter ({structured_bytes} chars), pdf-extract={:.3} ms/iter ({text_bytes} chars)",
            structured_time.as_secs_f64() * 1000.0,
            text_time.as_secs_f64() * 1000.0,
        );
    }
}
