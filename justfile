# List available recipes
default:
    @just --list

# Run the tests (Linux; needs libepoxy and Mesa EGL)
test *args:
    cargo test --locked {{ args }}

# Run clippy, warnings are errors
lint:
    cargo clippy --locked --all-targets --all-features -- --deny warnings

# Check documentation for warnings and broken links
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features

# Check dependencies for advisories, yanked versions, licenses and sources
deny:
    cargo deny --locked check

# Check the public API for breaking changes (default baseline: latest release)
semver *args:
    cargo semver-checks {{ args }}
