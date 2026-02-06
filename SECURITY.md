# Security Policy

## Supported Versions

Currently in active development towards v1.0.0.

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: Yes |

## Reporting a Vulnerability

If you discover a security vulnerability, please send an email to the project maintainers. Do not open a public issue.

## Security Advisories

### Known Dependencies (as of v0.1.0)

#### Unmaintained Dependencies

**bincode 1.3.3** (RUSTSEC-2025-0141)
- **Status**: Unmaintained
- **Risk Level**: Medium
- **Usage**: Storage serialization (header encoding, data serialization)
- **Mitigation**: Will be replaced with bincode 2.0 in v0.2.0 with file format version bump
- **Impact**: No active exploits known. Used in controlled serialization paths with trusted data.

**lru 0.12.5** (RUSTSEC-2026-0002)
- **Status**: Unsound (Stacked Borrows violation)
- **Risk Level**: Medium
- **Usage**: Transitive dependency via tantivy 0.25.0 (search indexing)
- **Mitigation**: Using latest tantivy version. Monitoring for upstream fix.
- **Impact**: Memory safety issue in search indexing only. Does not affect storage or API.

**number_prefix 0.4.0** (RUSTSEC-2025-0119)
- **Status**: Unmaintained
- **Risk Level**: Low
- **Usage**: Transitive dependency via indicatif (CLI progress bars)
- **Mitigation**: CLI-only dependency, not used in core storage or API
- **Impact**: Minimal risk, affects only CLI display formatting

#### Resolved Vulnerabilities

**idna 0.5.0** (RUSTSEC-2024-0421)
- **Status**: :white_check_mark: Fixed in v0.1.0
- **Resolution**: Upgraded `validator` from 0.18 to 0.19 (idna upgraded to 1.1.0)

## Security Best Practices

### For Users

1. **File Permissions**: Ensure `.cmem` files have appropriate permissions (recommended: 0600)
2. **Input Validation**: All API inputs are validated, but sanitize external data before storage
3. **Version Monitoring**: Watch for security updates in `CHANGELOG.md`

### For Developers

1. **Dependency Audits**: Run `cargo audit` regularly
2. **Supply Chain**: Review `Cargo.lock` changes before committing
3. **Testing**: All security patches must pass existing tests

## Security Features

- **BLAKE3 Checksums**: All file headers include integrity checksums
- **Version Checking**: File format version validation on load
- **Input Validation**: API layer validates all inputs with `validator` crate
- **Compression**: Zstd compression for data at rest
- **Type Safety**: Rust's type system prevents memory safety issues

## Threat Model

### In Scope
- Data integrity verification (checksums)
- Input validation and sanitization
- Safe serialization/deserialization
- Secure file format handling

### Out of Scope
- Encryption at rest (use filesystem encryption)
- Network security (API is HTTP, not HTTPS)
- Access control (use reverse proxy for auth)
- Audit logging (planned for future versions)

## Update Policy

Security updates will be released as:
- **Critical**: Immediate patch release (0.1.x)
- **High**: Next patch release (0.1.x)
- **Medium**: Next minor release (0.2.0)
- **Low**: Next major or minor release (1.0.0 or 0.2.0)

## Contact

For security questions or vulnerability reports:
- Open an issue with the `security` label
- Email: (to be configured)

