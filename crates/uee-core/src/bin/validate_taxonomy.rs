use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use uee_core::{TaxonomyRegistry, DIMENSIONS};

fn render_matrix(registry: &TaxonomyRegistry) -> Result<String, String> {
    let obligations = registry
        .assessment_obligations()
        .map_err(|error| format!("cannot materialize assessment obligations: {error}"))?;
    let dimension_names = [
        "Detection",
        "Classification",
        "Handling",
        "Evidence",
        "Recovery",
        "Governance",
    ];
    let mut matrix = String::from(
        "# Eventuality Master Matrix — Registry v1\n\n> Generated inventory: E001–E160 × six assurance dimensions = 960 assessment obligations. Every cell is initially `NOT_ASSESSED`. The identifiers are reserved slots, not approved event definitions. This matrix is a planning inventory, not proof of coverage.\n\n",
    );
    writeln!(matrix, "| ID | {} |", dimension_names.join(" | ")).unwrap();
    writeln!(
        matrix,
        "|---|{}|",
        dimension_names
            .iter()
            .map(|_| "---")
            .collect::<Vec<_>>()
            .join("|")
    )
    .unwrap();
    for row in obligations.chunks(DIMENSIONS.len()) {
        let id = &row[0].eventuality_id;
        writeln!(
            matrix,
            "| {id} | {} |",
            row.iter()
                .map(|_| "NOT_ASSESSED")
                .collect::<Vec<_>>()
                .join(" | ")
        )
        .unwrap();
    }
    matrix.push_str(
        "\nCanonical source: [`taxonomy/registry.v1.json`](../taxonomy/registry.v1.json). Validate the registry and regenerate obligations with `cargo run -p uee-core --bin uee-validate-taxonomy -- taxonomy/registry.v1.json`.\n",
    );
    Ok(matrix)
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(registry_path) = args.next() else {
        eprintln!("usage: uee-validate-taxonomy <registry.json> [--check-matrix <matrix.md>]");
        return ExitCode::from(2);
    };
    let check_matrix_path = match (args.next(), args.next(), args.next()) {
        (None, None, None) => None,
        (Some(flag), Some(path), None) if flag == "--check-matrix" => Some(path),
        _ => {
            eprintln!("expected optional arguments: --check-matrix <matrix.md>");
            return ExitCode::from(2);
        }
    };

    let bytes = match fs::read(&registry_path) {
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

    let matrix_checked = check_matrix_path.is_some();
    if let Some(matrix_path) = check_matrix_path.as_deref() {
        let expected = match render_matrix(&registry) {
            Ok(matrix) => matrix,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        };
        let actual = match fs::read_to_string(Path::new(matrix_path)) {
            Ok(matrix) => matrix,
            Err(error) => {
                eprintln!("cannot read assessment matrix: {error}");
                return ExitCode::FAILURE;
            }
        };
        if actual != expected {
            eprintln!("assessment matrix is stale; regenerate it from the canonical registry");
            return ExitCode::FAILURE;
        }
    }

    println!(
        "VALID registry={} taxonomy={} eventualities={} obligations={} initial_status=not_assessed matrix_checked={}",
        registry_path.to_string_lossy(),
        registry.taxonomy_version,
        registry.entries.len(),
        obligations.len(),
        matrix_checked
    );
    ExitCode::SUCCESS
}
