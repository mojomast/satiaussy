# Satia

Satia is a Rust CLI for sensory-specific satiety meal variety and snack planning. It builds a local, deterministic **sensory satisfaction map** for meals, packed lunches, leftovers, snack shelves, grazing trays, road-trip snacks, and event spreads.

Satia is body-neutral and educational. It does **not** count calories, prescribe diets, optimize weight, diagnose appetite/nutrition conditions, manage allergies, or replace clinician/dietitian guidance.

## Core instruments

1. **Sensory profile scoring** for foods/snacks across taste, texture, temperature, aroma, color salience, novelty, visibility, and access friction.
2. **Variety loop detection** for high-novelty, high-visibility, low-friction snack options that may renew interest and increase grazing risk.
3. **Meal satisfaction gap analysis** for monotony risk versus bounded contrast recommendations.
4. **Planning reports** as readable text or machine-friendly JSON.

## Install / build

```bash
cargo install --path .
# or build locally
cargo build --release
```

Run the binary:

```bash
satia --help
# or from the repo
./target/release/satia --help
```

## Usage examples

### Built-in sample

```bash
satia sample
satia sample --json
```

### Analyze a repetitive leftover lunch

```bash
satia analyze \
  --title "day three lunch" \
  --context leftovers \
  --item "label=pasta,role=anchor,flavor=savory,texture=soft,temp=warm,novelty=2,visibility=4,friction=5" \
  --item "label=sauce,role=anchor,flavor=savory,texture=soft,temp=warm,novelty=2,visibility=4,friction=5" \
  --boredom 9
```

### Analyze a high-variety snack shelf

```bash
satia analyze \
  --context snack_shelf \
  --item "label=chips,flavor=savory,texture=crunchy,temp=room,salty=8,novelty=9,visibility=9,friction=1" \
  --item "label=candy,flavor=sweet,texture=chewy,temp=room,sweet=9,novelty=9,visibility=9,friction=1" \
  --item "label=salsa,flavor=sour,texture=juicy,temp=cold,sour=8,novelty=8,visibility=8,friction=2" \
  --json
```

### Safety boundary flags

If a context involves eating-disorder concern, diabetes/carb-counting, allergy risk, choking/dysphagia, child-feeding conflict, pregnancy/medical nutrition, or a medical diet, pass `--safety`. Satia will keep the output neutral and suppress optimization-style planning recommendations.

```bash
satia analyze --context meal --safety allergy --item "label=soup,flavor=savory,texture=soft,temp=warm"
```

Supported safety values include `eating_disorder`, `diabetes`, `allergy`, `choking`, `child_feeding`, `pregnancy`, and `medical_diet`.

## Item field reference

`--item` accepts comma-separated `key=value` pairs:

- `label` / `name`
- `role`
- `portion_unit` / `unit`
- `flavor` (`savory`, `sweet`, `sour`, etc.)
- `texture` (`soft`, `crunchy`, `creamy`, `chewy`, `juicy`, etc.)
- `temp` / `temperature`
- taste scores 0-10: `sweet`, `salty`, `sour`, `bitter`, `umami`
- `aroma` 0-10
- `color` / `color_salience` 0-10
- `novelty` 0-10
- `visibility` 0-10
- `friction` / `access_friction` 0-10, where low means easy to access
- `reserve=true` to mark an item as stored out of the immediate visible presentation

## Test commands

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt
cargo test
cargo build --release
```

## Architecture

- `src/lib.rs` contains the domain model and deterministic rule engine:
  - `FoodContext`, `FoodItem`, `SensoryProfile`, `SafetyFlag`
  - sensory distance and item scoring
  - monotony, variety-loop, and bounded-contrast scoring
  - safety-boundary handling
  - text and JSON report rendering
- `src/main.rs` is a thin `clap` CLI wrapper around the library.
- `tests/cli.rs` contains integration tests using `assert_cmd`.

## Design boundaries

Satia intentionally avoids:

- body weight, calorie targets, or diet prescriptions
- medical nutrition advice
- allergy management claims
- eating-disorder intervention claims
- product databases, accounts, ads, affiliate links, or network APIs

It explains recommendations in sensory terms such as repetition, crunch/cream contrast, temperature shifts, visual salience, access friction, and visible novelty.
