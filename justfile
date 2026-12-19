# List available recipes
default:
    @just --list

# Run the tests (Linux; needs libepoxy and Mesa EGL)
test *args:
    cargo test --locked {{ args }}
