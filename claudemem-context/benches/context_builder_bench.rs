//! Benchmarks for the Context Building System

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use claudemem_context::{
    ContextBuilder, ContextConfig,
    sections::{HeaderSection, SummarySection, FooterSection},
    formatters::FormatterType,
    token::{TokenCalculator, TokenStrategy},
};

fn benchmark_token_calculator(c: &mut Criterion) {
    let calc = TokenCalculator::new()
        .with_strategy(TokenStrategy::Estimated);

    let text = "This is a test string with about twenty tokens in it for testing.";

    c.bench_function("token_count_estimated", |b| {
        b.iter(|| {
            black_box(calc.count_tokens(black_box(text)).unwrap())
        })
    });
}

fn benchmark_formatter(c: &mut Criterion) {
    let formatter = FormatterType::Plain.create_formatter();
    let text = "Test Heading";

    c.bench_function("format_heading", |b| {
        b.iter(|| {
            black_box(formatter.format_heading(black_box(text), 1))
        })
    });
}

fn benchmark_context_builder(c: &mut Criterion) {
    c.bench_function("context_builder_simple", |b| {
        b.iter(|| {
            let mut builder = ContextBuilder::new()
                .add_section(Box::new(HeaderSection::new()))
                .add_section(Box::new(SummarySection::new("Test summary content")))
                .add_section(Box::new(FooterSection::new()));

            black_box(builder.build().unwrap())
        })
    });
}

fn benchmark_config_loading(c: &mut Criterion) {
    c.bench_function("config_default", |b| {
        b.iter(|| {
            black_box(ContextConfig::new())
        })
    });
}

criterion_group!(
    benches,
    benchmark_token_calculator,
    benchmark_formatter,
    benchmark_context_builder,
    benchmark_config_loading
);
criterion_main!(benches);
