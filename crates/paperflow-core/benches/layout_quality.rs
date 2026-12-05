use std::hint::black_box;
use std::time::{Duration, Instant};

const ITERATIONS: usize = 50;

fn measure(mut run: impl FnMut() -> (usize, usize)) -> (Duration, usize, usize) {
    let started = Instant::now();
    let mut output_bytes = 0;
    let mut quality_metric = 0;
    for _ in 0..ITERATIONS {
        let (bytes, metric) = black_box(run());
        output_bytes = bytes;
        quality_metric = metric;
    }
    (
        started.elapsed() / ITERATIONS as u32,
        output_bytes,
        quality_metric,
    )
}

fn main() {
    let fixtures: [(&str, &[u8]); 3] = [
        (
            "mixed-layouts",
            include_bytes!("../../../tests/fixtures/m6/06-mixed-layouts.pdf"),
        ),
        (
            "hyphenated-boundary",
            include_bytes!("../../../tests/fixtures/m6/07-hyphenated-boundary.pdf"),
        ),
        (
            "heading-quality",
            include_bytes!("../../../tests/fixtures/m6/08-heading-quality.pdf"),
        ),
    ];

    println!("PaperFlow M6 layout-quality benchmark ({ITERATIONS} iterations per fixture)");
    println!("The raw extractor is the pre-M6 text baseline; times are same-machine comparisons, not promises.");
    for (name, bytes) in fixtures {
        let (raw_time, raw_bytes, raw_metric) = measure(|| {
            let pdf = pdfplumber::Pdf::open_bytes(black_box(bytes), None).expect("fixture parse");
            let text = pdf
                .pages()
                .into_iter()
                .map(|page| {
                    page.expect("page parse")
                        .extract_text(&Default::default())
                        .len()
                })
                .sum();
            (text, 0)
        });
        let (paperflow_time, markdown_bytes, quality_metric) = measure(|| {
            let report = paperflow_core::convert_pdf(black_box(bytes)).expect("fixture conversion");
            let headings = report
                .markdown
                .lines()
                .filter(|line| line.starts_with('#'))
                .count();
            let repaired = usize::from(report.markdown.contains("international"));
            (report.markdown.len(), headings + repaired)
        });
        println!(
            "{name}: raw={:.3} ms/iter ({raw_bytes} chars); paperflow={:.3} ms/iter ({markdown_bytes} bytes); quality={quality_metric}",
            raw_time.as_secs_f64() * 1000.0,
            paperflow_time.as_secs_f64() * 1000.0,
        );
        let _ = raw_metric;
    }
}
