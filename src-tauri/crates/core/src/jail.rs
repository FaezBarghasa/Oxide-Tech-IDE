use std::path::{Component, Path, PathBuf};
use crate::errors::{OxideError, OxideResult};

/// Immutable Workspace Jail Boundary for strict filesystem access control.
/// Enforces: Assert(Canonicalize(Path) ⊆ WorkspaceRoot)
#[derive(Debug, Clone)]
pub struct WorkspaceJail {
    allowed_roots: Vec<PathBuf>,
}

impl WorkspaceJail {
    /// Creates a new workspace jail rooted at `root`.
    pub fn new(root: impl AsRef<Path>) -> OxideResult<Self> {
        let root_path = root.as_ref();
        let canonical_root = if root_path.exists() {
            root_path.canonicalize().map_err(OxideError::IoError)?
        } else {
            // For non-existent roots during tests or initialization, normalize components
            normalize_path(root_path)
        };

        Ok(Self {
            allowed_roots: vec![canonical_root],
        })
    }

    /// Creates a workspace jail with multiple authorized roots.
    pub fn with_roots<P: AsRef<Path>>(roots: &[P]) -> OxideResult<Self> {
        let mut allowed = Vec::with_capacity(roots.len());
        for r in roots {
            let r_ref = r.as_ref();
            let canon = if r_ref.exists() {
                r_ref.canonicalize().map_err(OxideError::IoError)?
            } else {
                normalize_path(r_ref)
            };
            allowed.push(canon);
        }
        if allowed.is_empty() {
            return Err(OxideError::InvalidPath("No allowed roots specified for jail".into()));
        }
        Ok(Self {
            allowed_roots: allowed,
        })
    }

    /// Primary workspace root path.
    pub fn primary_root(&self) -> &Path {
        &self.allowed_roots[0]
    }

    /// List of all allowed roots.
    pub fn allowed_roots(&self) -> &[PathBuf] {
        &self.allowed_roots
    }

    /// Adds an additional allowed root to the jail.
    pub fn add_root(&mut self, root: impl AsRef<Path>) -> OxideResult<()> {
        let r_ref = root.as_ref();
        let canon = if r_ref.exists() {
            r_ref.canonicalize().map_err(OxideError::IoError)?
        } else {
            normalize_path(r_ref)
        };
        if !self.allowed_roots.contains(&canon) {
            self.allowed_roots.push(canon);
        }
        Ok(())
    }

    /// Validates and sanitizes a requested path against the workspace jail.
    /// Returns the verified canonicalized or normalized absolute path.
    pub fn sanitize_path(&self, requested_path: impl AsRef<Path>) -> OxideResult<PathBuf> {
        let raw_path = requested_path.as_ref();
        let path_str = raw_path.to_string_lossy();

        // 1. Null-byte rejection
        if path_str.contains('\0') {
            return Err(OxideError::InvalidPath("Path contains null byte".to_string()));
        }

        // 2. Resolve relative paths relative to primary workspace root
        let absolute_target = if raw_path.is_absolute() {
            raw_path.to_path_buf()
        } else {
            self.primary_root().join(raw_path)
        };

        // 3. Resolve canonical / normalized path
        let resolved_target = resolve_safely(&absolute_target)?;

        // 4. Assert resolved_target starts with at least one allowed root
        for root in &self.allowed_roots {
            if resolved_target.starts_with(root) {
                return Ok(resolved_target);
            }
        }

        // Violation: Target path is outside all allowed roots
        Err(OxideError::PathJailViolation {
            path: raw_path.to_path_buf(),
            jail_root: self.primary_root().to_path_buf(),
        })
    }

    /// Checks if a path is safe and contained within the jail without raising errors.
    pub fn is_safe(&self, path: impl AsRef<Path>) -> bool {
        self.sanitize_path(path).is_ok()
    }

    /// Returns a relative path from the primary workspace root if contained inside the jail.
    pub fn relative_to_root(&self, path: impl AsRef<Path>) -> OxideResult<PathBuf> {
        let safe_path = self.sanitize_path(path)?;
        for root in &self.allowed_roots {
            if let Ok(rel) = safe_path.strip_prefix(root) {
                return Ok(rel.to_path_buf());
            }
        }
        Err(OxideError::PathJailViolation {
            path: safe_path,
            jail_root: self.primary_root().to_path_buf(),
        })
    }
}

/// Helper to normalize path components (resolving `.` and `..`) without requiring file to exist.
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(p) => components.push(Component::Prefix(p)),
            Component::RootDir => components.push(Component::RootDir),
            Component::CurDir => {}
            Component::ParentDir => {
                if let Some(last) = components.last() {
                    if matches!(last, Component::Normal(_)) {
                        components.pop();
                    } else if !matches!(last, Component::RootDir) {
                        components.push(Component::ParentDir);
                    }
                }
            }
            Component::Normal(c) => components.push(Component::Normal(c)),
        }
    }
    components.into_iter().collect()
}

/// Safely resolves a path: if it exists, canonicalizes symlinks.
/// If it doesn't exist, canonicalizes the closest existing ancestor and normalizes the remainder.
fn resolve_safely(path: &Path) -> OxideResult<PathBuf> {
    if path.exists() {
        return path.canonicalize().map_err(OxideError::IoError);
    }

    // Walk up until an existing parent is found
    let mut ancestors = Vec::new();
    let mut current = path;

    while !current.exists() {
        if let Some(file_name) = current.file_name() {
            ancestors.push(file_name);
        }
        match current.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => current = parent,
            _ => break,
        }
    }

    let base_canonical = if current.exists() {
        current.canonicalize().map_err(OxideError::IoError)?
    } else {
        normalize_path(current)
    };

    let mut result = base_canonical;
    for segment in ancestors.into_iter().rev() {
        result.push(segment);
    }

    Ok(normalize_path(&result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_workspace_jail_allowed_access() {
        let dir = tempdir().unwrap();
        let jail = WorkspaceJail::new(dir.path()).unwrap();

        // Subfile inside jail
        let file_path = dir.path().join("src").join("main.rs");
        let sanitized = jail.sanitize_path(&file_path).unwrap();
        assert_eq!(sanitized, normalize_path(&file_path));

        // Relative path inside jail
        let rel_sanitized = jail.sanitize_path("src/lib.rs").unwrap();
        assert!(rel_sanitized.starts_with(jail.primary_root()));
    }

    #[test]
    fn test_workspace_jail_blocks_traversal() {
        let dir = tempdir().unwrap();
        let jail = WorkspaceJail::new(dir.path()).unwrap();

        // Directory traversal escape
        let malicious = dir.path().join("../../../../etc/passwd");
        let err = jail.sanitize_path(&malicious);
        assert!(err.is_err());
        assert!(matches!(err.unwrap_err(), OxideError::PathJailViolation { .. }));

        // Relative traversal escape
        let rel_malicious = "../../secret.key";
        let rel_err = jail.sanitize_path(rel_malicious);
        assert!(rel_err.is_err());
        assert!(matches!(rel_err.unwrap_err(), OxideError::PathJailViolation { .. }));
    }

    #[test]
    fn test_workspace_jail_null_byte() {
        let dir = tempdir().unwrap();
        let jail = WorkspaceJail::new(dir.path()).unwrap();

        let malicious = "src/main.rs\0/../../etc/passwd";
        let err = jail.sanitize_path(malicious);
        assert!(err.is_err());
        assert!(matches!(err.unwrap_err(), OxideError::InvalidPath(_)));
    }

    #[test]
    fn test_workspace_jail_multiple_roots() {
        let dir1 = tempdir().unwrap();
        let dir2 = tempdir().unwrap();

        let jail = WorkspaceJail::with_roots(&[dir1.path(), dir2.path()]).unwrap();

        let file1 = dir1.path().join("file1.txt");
        let file2 = dir2.path().join("file2.txt");
        let external = tempdir().unwrap();
        let file_ext = external.path().join("file3.txt");

        assert!(jail.sanitize_path(&file1).is_ok());
        assert!(jail.sanitize_path(&file2).is_ok());
        assert!(jail.sanitize_path(&file_ext).is_err());
    }
}
