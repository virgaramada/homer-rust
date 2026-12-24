# HOMER Rust

[![Rust](https://github.com/virgaramada/homer-rust/actions/workflows/rust.yml/badge.svg)](https://github.com/virgaramada/homer-rust/actions/workflows/rust.yml)

HOMER (Hotel Management Evaluation and Review) is being migrated from its
legacy Yii/PHP application to Rust. This repository starts the migration with
a dependency-free hotel domain library and unit-tested workflows.

Legacy source: [virgaramada/homer](https://github.com/virgaramada/homer).

## Current implementation

- Room and rate registration
- Date validation and reservation pricing
- Guest-capacity checks and overlapping-room reservation prevention
- Reservation, check-in, check-out, and cancellation state transitions
- Service charges and advance payments with balance calculations
- Inventory registration, receiving, and stock issue validation

The domain types are mapped to the source schema's `infra_room_info`,
`infra_room_type_info`, `res_room`, `res_room_info`, `res_adv_payment`,
`res_check_in`, `res_check_out`, and `inv_item_info` concepts.

## Migration status

This is a first, tested vertical slice—not a complete port of all legacy
features. The source repository contains 40 controllers, 94 models, 320 views,
and bundled Yii modules/extensions. The old web interface, persistence and
schema migrations, authentication/authorization, restaurant and purchasing
workflows, reporting, and remaining CRUD screens still need to be ported.
Until those are implemented, this code is not a drop-in replacement for the
PHP application.

## Run

Requires Rust stable.

```sh
cargo test
cargo run
```

The library is dependency-free so its domain tests run without a database or
external services. The executable currently provides a small startup message;
an HTTP interface and persistent storage are follow-up migration work.
