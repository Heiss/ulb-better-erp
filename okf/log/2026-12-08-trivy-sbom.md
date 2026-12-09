---
type: log-entry
date: 2026-12-08T19:00
kind: Decision and code
issues: [111]
---

Security audit in the job "Image" (owner, 2026-12-08): binary built with
cargo-auditable so scanners see its crates; Trivy on the image and the
repository fails on HIGH and CRITICAL with a fix; CycloneDX SBOM as CI
artifact with at least 100 Rust crates [D]. Trivy runs from an image pinned
by digest [D].
