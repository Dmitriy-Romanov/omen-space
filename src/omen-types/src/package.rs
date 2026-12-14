//! Is this OMEN Space install owned by a system package (e.g. the AUR's
//! `omen-space-git`)? Then the package manager updates it, and the in-app
//! updater must not build `setup.sh` over files the package owns.

use std::path::Path;

/// pacman's local package database.
pub const PACMAN_LOCAL_DB: &str = "/var/lib/pacman/local";

/// A file every OMEN Space install has, as pacman lists it (no leading `/`).
pub const DAEMON_PACKAGE_PATH: &str = "usr/libexec/omen-space/omen-space-daemon";

/// Slack for clock and filesystem timestamp differences, in seconds.
const MTIME_SLACK_SECS: u64 = 120;

/// Name of the pacman package that installed the daemon binary now on disk,
/// if any.
pub fn installed_package() -> Option<String> {
    installed_package_in(Path::new(PACMAN_LOCAL_DB), Path::new("/"))
}

/// Like [`installed_package`], with the database and filesystem root given.
///
/// pacman keeps listing a package as the owner after `setup.sh` copied its
/// own build over the same paths (someone who once ran `makepkg -si`, then
/// moved to `setup.sh`). Files from a package keep their build-time mtime,
/// which is before the package's install date. A copy made later is newer.
/// So the package only counts if the binary isn't newer than its install.
pub fn installed_package_in(db: &Path, root: &Path) -> Option<String> {
    let (name, installed_at) = package_owning(db, DAEMON_PACKAGE_PATH)?;
    let mtime = std::fs::metadata(root.join(DAEMON_PACKAGE_PATH))
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    (mtime <= installed_at.saturating_add(MTIME_SLACK_SECS)).then_some(name)
}

/// Name and install date (Unix seconds) of the package in pacman database
/// `db` whose file list contains `path` (as pacman stores it: relative, no
/// leading `/`).
///
/// Only entries whose directory name contains "omen" are read, so a check
/// doesn't scan the file lists of every installed package. Packages that ship
/// OMEN Space are expected to have it in their name (`omen-space`,
/// `omen-space-git`, ...).
pub fn package_owning(db: &Path, path: &str) -> Option<(String, u64)> {
    let mut entries: Vec<_> = std::fs::read_dir(db)
        .ok()?
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .to_lowercase()
                .contains("omen")
        })
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries.into_iter().find_map(|dir| {
        let files = std::fs::read_to_string(dir.join("files")).ok()?;
        if !files.lines().any(|l| l.trim_end() == path) {
            return None;
        }
        let desc = std::fs::read_to_string(dir.join("desc")).ok()?;
        let installed_at = desc_field(&desc, "INSTALLDATE")?.parse().ok()?;
        Some((desc_field(&desc, "NAME")?, installed_at))
    })
}

/// AUR helper command that updates `package`. VCS packages (`*-git`) are
/// only rebuilt with `--devel`.
pub fn update_command(package: &str) -> &'static str {
    if package.ends_with("-git") {
        "yay -Syu --devel"
    } else {
        "yay -Syu"
    }
}

/// First value of `%FIELD%` in a pacman `desc` file.
fn desc_field(desc: &str, field: &str) -> Option<String> {
    let header = format!("%{field}%");
    let mut lines = desc.lines();
    lines.find(|l| l.trim() == header)?;
    lines
        .next()
        .map(|l| l.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> (tempdir::Dir, std::path::PathBuf) {
        let d = tempdir::Dir::new();
        let p = d.path().to_path_buf();
        (d, p)
    }

    fn add_pkg(db: &Path, dir: &str, name: &str, files: &[&str]) {
        add_pkg_at(db, dir, name, files, 1_800_000_000);
    }

    fn add_pkg_at(db: &Path, dir: &str, name: &str, files: &[&str], installed_at: u64) {
        let p = db.join(dir);
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(
            p.join("desc"),
            format!("%NAME%\n{name}\n\n%VERSION%\n2.8.2-1\n\n%INSTALLDATE%\n{installed_at}\n"),
        )
        .unwrap();
        std::fs::write(p.join("files"), format!("%FILES%\n{}\n", files.join("\n"))).unwrap();
    }

    #[test]
    fn finds_the_package_that_owns_the_daemon() {
        let (_d, db) = db();
        add_pkg(&db, "bash-5.3-1", "bash", &["usr/bin/bash"]);
        add_pkg(
            &db,
            "omen-space-git-2.8.2.r12.gb3e5f9a-1",
            "omen-space-git",
            &[
                "usr/",
                "usr/libexec/omen-space/",
                DAEMON_PACKAGE_PATH,
                "usr/bin/omen-gui",
            ],
        );
        assert_eq!(
            package_owning(&db, DAEMON_PACKAGE_PATH),
            Some(("omen-space-git".to_string(), 1_800_000_000))
        );
    }

    /// A daemon binary under `root` with the given mtime.
    fn root_with_daemon(mtime: u64) -> (tempdir::Dir, std::path::PathBuf) {
        let (d, root) = db();
        let bin = root.join(DAEMON_PACKAGE_PATH);
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, b"daemon").unwrap();
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(mtime);
        std::fs::File::options()
            .write(true)
            .open(&bin)
            .unwrap()
            .set_modified(t)
            .unwrap();
        (d, root)
    }

    #[test]
    fn packaged_binary_counts_as_package_install() {
        let (_d, db) = db();
        add_pkg_at(
            &db,
            "omen-space-git-2.8.2-1",
            "omen-space-git",
            &[DAEMON_PACKAGE_PATH],
            2_000,
        );
        // Packaged files keep their build time, before the install.
        let (_r, root) = root_with_daemon(1_500);
        assert_eq!(
            installed_package_in(&db, &root).as_deref(),
            Some("omen-space-git")
        );
    }

    #[test]
    fn setup_sh_copy_over_an_old_package_is_not_a_package_install() {
        let (_d, db) = db();
        add_pkg_at(
            &db,
            "omen-space-git-2.0.0-1",
            "omen-space-git",
            &[DAEMON_PACKAGE_PATH],
            2_000,
        );
        // setup.sh copied a newer build over it months later.
        let (_r, root) = root_with_daemon(2_000 + 90 * 24 * 3600);
        assert_eq!(installed_package_in(&db, &root), None);
    }

    #[test]
    fn no_package_for_a_setup_sh_install() {
        let (_d, db) = db();
        add_pkg(&db, "bash-5.3-1", "bash", &["usr/bin/bash"]);
        // An unrelated "omen" package that doesn't ship the daemon.
        add_pkg(
            &db,
            "omen-rgb-keyboard-dkms-git-1.5-1",
            "omen-rgb-keyboard-dkms-git",
            &["usr/src/"],
        );
        assert_eq!(package_owning(&db, DAEMON_PACKAGE_PATH), None);
    }

    #[test]
    fn missing_database_means_no_package() {
        assert_eq!(
            package_owning(Path::new("/nonexistent/pacman/local"), DAEMON_PACKAGE_PATH),
            None
        );
    }

    #[test]
    fn devel_flag_only_for_git_packages() {
        assert_eq!(update_command("omen-space-git"), "yay -Syu --devel");
        assert_eq!(update_command("omen-space"), "yay -Syu");
    }

    #[test]
    fn reads_name_from_desc() {
        assert_eq!(
            desc_field("%FILENAME%\nx.pkg\n\n%NAME%\nomen-space\n", "NAME").as_deref(),
            Some("omen-space")
        );
        assert_eq!(desc_field("%VERSION%\n1\n", "NAME"), None);
    }

    /// Minimal temporary directory (no extra dev-dependency).
    mod tempdir {
        pub struct Dir(std::path::PathBuf);
        impl Dir {
            pub fn new() -> Self {
                use std::sync::atomic::{AtomicU32, Ordering};
                static N: AtomicU32 = AtomicU32::new(0);
                let p = std::env::temp_dir().join(format!(
                    "omen-pkg-test-{}-{}",
                    std::process::id(),
                    N.fetch_add(1, Ordering::Relaxed)
                ));
                std::fs::create_dir_all(&p).unwrap();
                Dir(p)
            }
            pub fn path(&self) -> &std::path::Path {
                &self.0
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }
}
