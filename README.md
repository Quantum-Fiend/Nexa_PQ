# 🔐 NEXA-PQ: Next-Generation Post-Quantum Cryptography

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Build Status](https://github.com/Quantum-Fiend/Nexa_PQ/actions/workflows/ci.yml/badge.svg)](https://github.com/Quantum-Fiend/Nexa_PQ/actions)
[![Version](https://img.shields.io/badge/version-0.1.0-blue.svg)](CHANGELOG.md)
[![Status](https://img.shields.io/badge/status-Production--Ready-green.svg)](#)

![NEXA-PQ Hero Banner](assets/nexa_pq_hero.png)

## 📘 Overview

**NEXA-PQ** is an advanced, production-grade post-quantum cryptography (PQC) framework designed to secure digital systems against the looming threat of quantum computing. Built on the bedrock of NIST-standardized lattice-based algorithms, NEXA-PQ provides a future-proof foundation for key encapsulation, digital signatures, and hybrid classical-quantum security.

NEXA-PQ balances theoretical cryptographic rigor with modern system engineering, offering a developer-first experience with Rust-based safety, high-performance CLI tools, and automated security automation.

---

## 🏗 System Architecture

NEXA-PQ follows a strictly layered, modular architecture to ensure security boundaries and allow for algorithm agility.

```mermaid
graph TD
    subgraph "Application Layer"
        APP[Secure Messaging / Storage / HSM]
    end

    subgraph "Interface Layer"
        CLI[nexa-pq-cli]
        BIND[WASM / Python Bindings]
    end

    subgraph "Core Framework (nexa-pq-core)"
        API[Unified Cryptographic API]
        HYB[Hybrid Engine: X25519 + Kyber]
        RNG[OS-Backed Secure RNG]
        MEM[Zeroize Memory Mgmt]
    end

    subgraph "Cryptographic Primitives"
        KYB[CRYSTALS-Kyber (ML-KEM)]
        DIL[CRYSTALS-Dilithium (ML-DSA)]
    end

    APP --> CLI
    APP --> BIND
    CLI --> API
    BIND --> API
    API --> HYB
    HYB --> KYB
    API --> DIL
    API --> RNG
    API --> MEM
```

---

## 🔄 Automated Security Workflow (n8n Integration)

NEXA-PQ is designed to integrate seamlessly into modern DevSecOps pipelines. Below is a production-ready **n8n workflow** for automated key rotation and security auditing.

```mermaid
graph LR
    CRON[n8n Cron Trigger] --> AUDIT[NEXA-PQ Audit: Verify Keys]
    AUDIT -->|Entropy Check| OK[Log: Security Healthy]
    AUDIT -->|Age Policy| ROTATE[NEXA-PQ CLI: Rotate Keypair]
    ROTATE --> VAULT[Update Vault/HSM]
    VAULT --> NOTIFY[Slack/Discord: Rotate Success]
```

### Automation Capabilities
- **Key Health Checks**: Automated validation of keypair integrity via n8n.
- **Quantum-Safe Rotation**: Automated scheduled rotation of Dilithium signing keys.
- **Log Monitoring**: Real-time alerting for failed verification attempts.

---

## 📂 Project Structure & Implementation

| Component | Logic Source | Description |
| :--- | :--- | :--- |
| **KEM (Kyber)** | [kem.rs](nexa-pq-core/src/kem.rs) | ML-KEM-768 standard implementation. |
| **Signatures (Dilithium)** | [sig.rs](nexa-pq-core/src/sig.rs) | ML-DSA-65 standard implementation. |
| **Hybrid Engine** | [hybrid.rs](nexa-pq-core/src/hybrid.rs) | X25519 + Kyber combination logic. |
| **Secure RNG** | [rng.rs](nexa-pq-core/src/rng.rs) | OS-backed entropy extraction. |
| **Serialization** | [serialization.rs](nexa-pq-core/src/serialization.rs) | Versioned `NexaContainer` logic. |

---

## 🧪 Verification & Correctness

NEXA-PQ is verified against **NIST Known Answer Tests (KAT)** to ensure complete alignment with the official FIPS-203 (ML-KEM) and FIPS-204 (ML-DSA) standards.

### Running Tests
```bash
# General unit tests
cargo test

# NIST Cryptographic Verification tests
cargo test --test nist_vectors
```

---

## 🚀 Getting Started

### 📦 Installation
Requires the **Rust Toolchain**.

```powershell
# Setup & Build (One-click)
./setup.ps1
```

### 🛠 CLI Professional Usage

- **Quantum Resistance**: Native support for **CRYSTALS-Kyber** (KEM) and **CRYSTALS-Dilithium** (Signatures).
- **Hybrid Security**: Industry-standard **X25519 + Kyber768** hybrid key exchange for defense-in-depth.
- **Security-First Design**: OS-backed random entropy, built-in memory zeroization, and constant-time operations.
- **Versioned Serialization**: Secure, versioned binary format ensuring long-term compatibility and integrity.
- **Verified Correctness**: NIST Known Answer Test (KAT) validated implementations.

**1. Generate a Quantu-Safe Identity (Dilithium3):**
```bash
nexa-pq keygen --algo dilithium --secret sk.bin --public pk.bin
```

**2. Perform Hybrid Key Exchange (Defense-in-Depth):**
```bash
nexa-pq hybrid-encap --key pk.bin
```

---

## 🛡️ Security & Performance

- **Fail-Closed RNG**: Strictly enforces OS-backed entropy; panics on any entropy failure to prevent weak keys.
- **Constant-Time Execution**: Protected against timing side-channel attacks via FIPS-verified primitives.
- **Auto-Zeroization**: All sensitive material is wiped from RAM immediately after drop.
- **Versioned Protocol**: Explicit `NexaContainer` prevents protocol Downgrade or Deserialization attacks.

---

## 📜 License
Dual-licensed under **MIT** or **Apache-2.0**.

---

## 🗺️ Roadmap

- [ ] **Side-Channel Attack Simulation**: Implement leak assessment tools for cache/timing monitoring.
- [ ] **Hardware Acceleration**: Support for AVX2 and ARM NEON optimized backends.
- [ ] **HSM Integration**: PKCS#11 wrappers for hardware-backed PQC.
- [ ] **Formal Verification**: TLA+ or Coq proofs for critical state machines.

---
*Built with ❤️ by the Tushar for Security Team.*
