use std::env;
use std::fs;
use std::process::ExitCode;
use uee_core::TaxonomyRegistry;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: uee-validate-taxonomy <registry.json>");
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        eprintln!("expected exactly one registry path");
        return ExitCode::from(2);
    }
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("cannot read taxonomy registry: {error}");
            return ExitCode::FAILURE;
        }
    };
    let registry: TaxonomyRegistry = match serde_json::from_slice(&bytes) {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("invalid taxonomy registry JSON: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = registry.validate_complete() {
        eprintln!("taxonomy registry validation failed: {error}");
        return ExitCode::FAILURE;
    }
    let obligations = match registry.assessment_obligations() {
        Ok(obligations) => obligations,
        Err(error) => {
            eprintln!("cannot materialize assessment obligations: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "VALID registry={} taxonomy={} eventualities={} obligations={} initial_status=not_assessed",
        path.to_string_lossy(),
        registry.taxonomy_version,
        registry.entries.len(),
        obligations.len()
    );
    ExitCode::SUCCESS
}
