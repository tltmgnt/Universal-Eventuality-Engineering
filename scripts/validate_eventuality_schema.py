#!/usr/bin/env python3
"""Validate the published UEE v1 JSON Schema against positive and negative cases."""
import json
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "schemas" / "eventuality.schema.json"


def valid_record():
    return {
        "schema_version": "1.0.0",
        "id": "E001",
        "title": "Example eventuality",
        "assessments": [
            {"dimension": name, "status": "not_assessed", "evidence": []}
            for name in (
                "detection",
                "classification",
                "handling",
                "persistence",
                "governance",
                "verification",
            )
        ],
    }


def main():
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)

    baseline = valid_record()
    assert validator.is_valid(baseline), "valid v1 record was rejected"

    cases = []
    missing_version = valid_record()
    del missing_version["schema_version"]
    cases.append(("missing schema version", missing_version))

    unsupported_version = valid_record()
    unsupported_version["schema_version"] = "2.0.0"
    cases.append(("unsupported schema version", unsupported_version))

    duplicate_dimension = valid_record()
    duplicate_dimension["assessments"][-1]["dimension"] = "detection"
    cases.append(("duplicate dimension", duplicate_dimension))

    missing_dimension = valid_record()
    missing_dimension["assessments"].pop()
    cases.append(("missing dimension", missing_dimension))

    unknown_dimension = valid_record()
    unknown_dimension["assessments"][0]["dimension"] = "recovery"
    cases.append(("unknown dimension", unknown_dimension))

    malformed_evidence = valid_record()
    malformed_evidence["assessments"][0]["evidence"] = [
        {
            "commit": "main",
            "sha256": "not-a-digest",
            "artifact": "",
            "outcome": "pass",
        }
    ]
    cases.append(("malformed evidence", malformed_evidence))

    for label, record in cases:
        if validator.is_valid(record):
            raise AssertionError(f"invalid case unexpectedly accepted: {label}")

    print(f"JSON Schema valid; {1 + len(cases)} contract cases passed.")


if __name__ == "__main__":
    main()
