# 🔐 NEXA-PQ: Next-Generation Post-Quantum Cryptography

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

## 📂 Project Structure

```text
NEXA-PQ/
├── .github/workflows/      # 🤖 GitHub Actions CI/CD
├── assets/                 # 🎨 Professional Banners & Logos
├── nexa-pq-core/           # 🧠 Core Cryptographic Library
│   ├── src/
│   │   ├── hybrid.rs       # 🔗 X25519 + Kyber Hybrid Engine
│   │   ├── rng.rs          # 🎲 OS-Backed Secure Randomness
│   │   ├── serialization.rs # 📦 Versioned Binary Format
│   │   └── sig.rs          # ✍️ Dilithium Signatures
│   └── benches/            # 📊 Performance Criterion Benches
├── nexa-pq-cli/            # 🖥️ Command Line Utility
│   └── src/main.rs         # 🛠️ CLI Entry & Tooling
└── SECURITY.md             # 🛡️ Threat Model & Security Policy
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
*Built with ❤️ by the Tushar for Security Team.*
