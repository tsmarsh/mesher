# Mesher

Mesher is a Rust CLI that generates MeshQL configurations from existing databases or DDL files using a guided questionnaire.

## Goals

- Connect to a data source, introspect schema, and extract DDL metadata.
- Ask targeted questions about what to model as objects, fields, and relationships.
- Generate MeshQL Graphlette/Restlette config and schemas.
- Optionally surface stored procedures as API workflows.

## Usage (stub)

```bash
cargo run -- survey --help
```

## Status

This repository is scaffolding for the upcoming questionnaire-driven generator.
