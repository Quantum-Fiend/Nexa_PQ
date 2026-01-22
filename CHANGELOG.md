# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-01-22

### Added
- **Core Cryptographic Engine**: Implementation of CRYSTALS-Kyber (KEM) and CRYSTALS-Dilithium (Signatures).
- **Hybrid Security**: X25519 + Kyber768 hybrid key exchange mode.
- **Security Hardening**: OS-backed secure RNG and automatic memory zeroization.
- **Versioned Serialization**: `NexaContainer` for secure, versioned binary data handling.
- **CLI Tooling**: Professional command-line interface with rich progress indicators.
- **Production Readiness**: Optimized release profiles (LTO, strip), CI/CD workflows, and Criterion benchmarks.
- **Verification**: NIST Known Answer Test (KAT) integration for cryptographic proof of correctness.
