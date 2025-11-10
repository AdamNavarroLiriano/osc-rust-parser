# Distribution Guide

## Python Package (PyPI)

### Prerequisites
1. Install required tools:
   ```bash
   pip install maturin twine
   ```

2. Create accounts:
   - [PyPI](https://pypi.org/account/register/)
   - [TestPyPI](https://test.pypi.org/account/register/) (for testing)

### Building Wheels

#### For current platform:
```bash
maturin build --release
```

#### For multiple platforms (using CI):
Use GitHub Actions to build wheels for multiple platforms automatically.

### Publishing

#### Test on TestPyPI first:
```bash
maturin publish --repository testpypi
```

#### Publish to PyPI:
```bash
maturin publish
```

### Using CI/CD (Recommended)

Create `.github/workflows/release.yml` for automated building and publishing.

## Rust Binary Distribution

### 1. Cargo (crates.io)

Update `Cargo.toml`:
```toml
[package]
name = "osc-parser"
version = "0.1.0"
edition = "2021"
description = "Fast OSC (OpenStreetMap Change) file parser"
license = "MIT"
repository = "https://github.com/yourusername/osc-parser"
homepage = "https://github.com/yourusername/osc-parser"
documentation = "https://docs.rs/osc-parser"
keywords = ["osm", "openstreetmap", "osc", "xml", "parser"]
categories = ["parsing", "command-line-utilities"]

[[bin]]
name = "osc-parser"
path = "src/bin/quick_xml_reader.rs"
```

Publish:
```bash
cargo publish
```

### 2. GitHub Releases

Create binaries for multiple platforms:
```bash
# macOS (ARM64)
cargo build --release --target aarch64-apple-darwin

# macOS (Intel)
cargo build --release --target x86_64-apple-darwin

# Linux
cargo build --release --target x86_64-unknown-linux-gnu

# Windows
cargo build --release --target x86_64-pc-windows-gnu
```

### 3. Homebrew (macOS/Linux)

Create a Homebrew formula in a tap repository.

## Docker Distribution

Create `Dockerfile`:
```dockerfile
FROM rust:1.70 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/osc-parser /usr/local/bin/
CMD ["osc-parser"]
```

Build and publish:
```bash
docker build -t yourusername/osc-parser .
docker push yourusername/osc-parser
```

## npm Package (Node.js bindings)

Use `napi-rs` to create Node.js bindings:
```bash
npm install -g @napi-rs/cli
napi new
```

## Distribution Checklist

- [ ] Update version numbers in `Cargo.toml` and `pyproject.toml`
- [ ] Update CHANGELOG.md
- [ ] Tag release in git: `git tag v0.1.0`
- [ ] Test on TestPyPI
- [ ] Publish to PyPI
- [ ] Publish to crates.io
- [ ] Create GitHub release with binaries
- [ ] Update documentation
- [ ] Announce on relevant forums/communities