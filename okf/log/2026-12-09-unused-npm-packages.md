---
type: log-entry
date: 2026-12-09T08:10
kind: Code
issues: [121]
---

The skeleton's WebGPU packages `vgpu` and `@vgpu/wgsl`, their Vite plugin
and `tsconfig` types are removed, and the override of
`@modelcontextprotocol/server`, which only `vgpu` pulled in. New check
`cargo xtask npm-deps` in the CI job "Fragments and OKF log": every
dependency of a tracked `package.json` is imported, run by a script, a peer
of a direct dependency, or an `@types/` package of a used one; every
override is in the lock file. On the old `main` it reports `vgpu`.
