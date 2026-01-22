# 🛡 NEXA-PQ Security Policy

## Constant-Time Execution
NEXA-PQ utilizes the `pqc_kyber` and `pqc_dilithium` crates, which are designed for constant-time execution to prevent timing side-channel attacks. Our wrappers maintain these guarantees by avoiding data-dependent branching on sensitive values.

## Secure Randomness (RNG)
We follow a **fail-closed** strategy for entropy. All randomness is sourced from the Operating System's cryptographically secure RNG (`OsRng`). If the OS fails to provide sufficient entropy, the system will panic to prevent the use of weak keys.

## Memory Safety
- **Zeroization**: Sensitive data, including secret keys and intermediate shared secrets, are automatically zeroed out from memory when dropped using the `zeroize` crate.
- **Rust Foundation**: The use of Rust ensures memory safety, preventing buffer overflows and use-after-free vulnerabilities common in C/C++ implementations.

## Threat Model
NEXA-PQ is designed to protect against:
- **Classical Adversaries**: Standard cryptographic attacks.
- **Quantum Adversaries**: Attacks using Shor's or Grover's algorithms.
- **Persistence Attacks**: Versioned serialization ensures that old, potentially compromised formats are not blindly accepted.

### Out of Scope
- Physical access attacks (cold boot, hardware probing).
- Compromised Operating System or underlying hardware.

## Reporting a Vulnerability
If you discover a security issue, please contact us at `security@nexa-pq.io`.
