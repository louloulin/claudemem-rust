//! Migration system for .cmem file format
//!
//! This module provides a framework for versioning and migrating .cmem files.
//! Migrations are versioned, reversible, and idempotent.

use crate::storage::error::StorageError;
use async_trait::async_trait;
use std::fmt;
use thiserror::Error;

/// Semantic version for migrations
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SchemaVersion {
    /// Major version (incompatible changes)
    pub major: u16,
    /// Minor version (backward-compatible features)
    pub minor: u16,
    /// Patch version (backward-compatible bug fixes)
    pub patch: u16,
}

impl SchemaVersion {
    /// Create a new version
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Version 0.0.0 (uninitialized)
    pub const ZERO: Self = Self::new(0, 0, 0);

    /// Version 0.1.0 (initial schema)
    pub const V0_1_0: Self = Self::new(0, 1, 0);

    /// Check if this version is compatible with another
    ///
    /// Major versions must match exactly. Minor and patch can be >=.
    pub fn is_compatible_with(&self, other: SchemaVersion) -> bool {
        if self.major != other.major {
            return false;
        }
        if self.minor > other.minor {
            return false;
        }
        true
    }

    /// Format as string
    pub fn to_string(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl fmt::Display for SchemaVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Migration error types
#[derive(Error, Debug)]
pub enum MigrationError {
    /// Version mismatch
    #[error("Version mismatch: expected {expected}, found {found}")]
    VersionMismatch {
        expected: SchemaVersion,
        found: SchemaVersion,
    },

    /// Migration already applied
    #[error("Migration {version} already applied")]
    AlreadyApplied { version: SchemaVersion },

    /// Migration not found
    #[error("Migration {version} not found")]
    NotFound { version: SchemaVersion },

    /// Rollback not supported
    #[error("Rollback not supported for migration {version}")]
    RollbackNotSupported { version: SchemaVersion },

    /// Migration failed
    #[error("Migration failed: {0}")]
    Failed(String),

    /// Rollback failed
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),

    /// Concurrent modification
    #[error("Concurrent modification during migration")]
    ConcurrentModification,
}

impl From<MigrationError> for StorageError {
    fn from(err: MigrationError) -> Self {
        StorageError::Other(err.to_string())
    }
}

/// Migration trait
///
/// Implementations must be:
/// - **Idempotent**: Can be applied multiple times safely
/// - **Reversible**: Must provide down() for rollback (unless explicitly unsupported)
/// - **Transactional**: Must leave the database in a consistent state
#[async_trait]
pub trait Migration: Send + Sync {
    /// Get the migration version
    fn version(&self) -> SchemaVersion;

    /// Get migration description
    fn description(&self) -> &str;

    /// Apply the migration (upgrade)
    ///
    /// This must be idempotent - calling it multiple times should be safe.
    async fn up(&mut self) -> Result<(), MigrationError>;

    /// Rollback the migration (downgrade)
    ///
    /// Returns Err if rollback is not supported for this migration.
    async fn down(&mut self) -> Result<(), MigrationError>;

    /// Check if this migration can be rolled back
    ///
    /// Default implementation returns true (all migrations should support rollback).
    fn supports_rollback(&self) -> bool {
        true
    }
}

/// Migration registry
///
/// Maintains an ordered list of available migrations.
pub struct MigrationRegistry {
    migrations: Vec<Box<dyn Migration>>,
}

impl MigrationRegistry {
    /// Create a new registry
    pub fn new() -> Self {
        Self {
            migrations: Vec::new(),
        }
    }

    /// Register a migration
    ///
    /// Migrations must be registered in version order.
    pub fn register(&mut self, migration: Box<dyn Migration>) -> Result<(), MigrationError> {
        // Check for duplicate versions
        let version = migration.version();
        for existing in &self.migrations {
            if existing.version() == version {
                return Err(MigrationError::Failed(format!(
                    "Duplicate migration version: {}",
                    version
                )));
            }
        }

        // Insert in version order
        let pos = self.migrations.partition_point(|m| m.version() < version);
        self.migrations.insert(pos, migration);

        Ok(())
    }

    /// Get all migrations in order
    pub fn all(&self) -> &[Box<dyn Migration>] {
        &self.migrations
    }

    /// Get migrations that need to be applied to reach target version
    pub fn get_path(
        &self,
        from: SchemaVersion,
        to: SchemaVersion,
    ) -> Result<Vec<&Box<dyn Migration>>, MigrationError> {
        if from == to {
            return Ok(Vec::new());
        }

        // Find current and target positions
        let from_pos = self
            .migrations
            .iter()
            .position(|m| m.version() == from)
            .ok_or(MigrationError::NotFound { version: from })?;

        let to_pos = self
            .migrations
            .iter()
            .position(|m| m.version() == to)
            .ok_or(MigrationError::NotFound { version: to })?;

        if to_pos > from_pos {
            // Upgrade path
            Ok(self.migrations[from_pos + 1..=to_pos].iter().collect())
        } else {
            // Downgrade path (reverse order)
            Ok(self.migrations[to_pos + 1..=from_pos]
                .iter()
                .rev()
                .collect())
        }
    }

    /// Get the latest version
    pub fn latest_version(&self) -> SchemaVersion {
        self.migrations
            .last()
            .map(|m| m.version())
            .unwrap_or(SchemaVersion::ZERO)
    }
}

impl Default for MigrationRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestMigration {
        version: SchemaVersion,
        description: String,
        applied: std::sync::Arc<std::sync::atomic::AtomicBool>,
        rolled_back: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl TestMigration {
        fn new(version: SchemaVersion, description: &str) -> Self {
            Self {
                version,
                description: description.to_string(),
                applied: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                rolled_back: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            }
        }

        fn is_applied(&self) -> bool {
            self.applied.load(std::sync::atomic::Ordering::SeqCst)
        }

        fn is_rolled_back(&self) -> bool {
            self.rolled_back.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    #[async_trait::async_trait]
    impl Migration for TestMigration {
        fn version(&self) -> SchemaVersion {
            self.version
        }

        fn description(&self) -> &str {
            &self.description
        }

        async fn up(&mut self) -> Result<(), MigrationError> {
            self.applied
                .store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }

        async fn down(&mut self) -> Result<(), MigrationError> {
            self.rolled_back
                .store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }
    }

    #[test]
    fn test_version_ordering() {
        assert!(SchemaVersion::V0_1_0 < SchemaVersion::new(0, 2, 0));
        assert!(SchemaVersion::new(0, 1, 1) > SchemaVersion::V0_1_0);
        assert_eq!(SchemaVersion::V0_1_0, SchemaVersion::new(0, 1, 0));
    }

    #[test]
    fn test_version_compatibility() {
        let v1 = SchemaVersion::new(0, 1, 0);
        let v2 = SchemaVersion::new(0, 2, 0);
        let v3 = SchemaVersion::new(1, 0, 0);

        assert!(v1.is_compatible_with(v1));
        assert!(v1.is_compatible_with(v2));
        assert!(!v1.is_compatible_with(v3));
    }

    #[test]
    fn test_registry_ordering() {
        let mut registry = MigrationRegistry::new();

        // Register out of order
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::V0_1_0,
                "v0.1.0",
            )))
            .unwrap();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::new(0, 3, 0),
                "v0.3.0",
            )))
            .unwrap();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::new(0, 2, 0),
                "v0.2.0",
            )))
            .unwrap();

        let versions: Vec<_> = registry.all().iter().map(|m| m.version()).collect();
        assert_eq!(
            versions,
            vec![
                SchemaVersion::V0_1_0,
                SchemaVersion::new(0, 2, 0),
                SchemaVersion::new(0, 3, 0),
            ]
        );
    }

    #[test]
    fn test_upgrade_path() {
        let mut registry = MigrationRegistry::new();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::V0_1_0,
                "v0.1.0",
            )))
            .unwrap();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::new(0, 2, 0),
                "v0.2.0",
            )))
            .unwrap();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::new(0, 3, 0),
                "v0.3.0",
            )))
            .unwrap();

        let path = registry
            .get_path(SchemaVersion::V0_1_0, SchemaVersion::new(0, 3, 0))
            .unwrap();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0].version(), SchemaVersion::new(0, 2, 0));
        assert_eq!(path[1].version(), SchemaVersion::new(0, 3, 0));
    }

    #[test]
    fn test_downgrade_path() {
        let mut registry = MigrationRegistry::new();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::V0_1_0,
                "v0.1.0",
            )))
            .unwrap();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::new(0, 2, 0),
                "v0.2.0",
            )))
            .unwrap();
        registry
            .register(Box::new(TestMigration::new(
                SchemaVersion::new(0, 3, 0),
                "v0.3.0",
            )))
            .unwrap();

        let path = registry
            .get_path(SchemaVersion::new(0, 3, 0), SchemaVersion::V0_1_0)
            .unwrap();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0].version(), SchemaVersion::new(0, 3, 0));
        assert_eq!(path[1].version(), SchemaVersion::new(0, 2, 0));
    }
}
