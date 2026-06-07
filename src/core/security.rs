use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::database::Database;

/// Security level for commands
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecurityLevel {
    /// Owner only
    Owner = 5,
    /// Group admins with admin rights
    GroupAdmin = 4,
    /// Group members
    GroupMember = 3,
    /// PM only
    Pm = 2,
    /// Unrestricted
    Unrestricted = 1,
    /// Inline everyone
    InlineEveryone = 0,
}

impl SecurityLevel {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "owner" => Some(Self::Owner),
            "group_admin" | "admin" => Some(Self::GroupAdmin),
            "group_member" | "member" => Some(Self::GroupMember),
            "pm" => Some(Self::Pm),
            "unrestricted" => Some(Self::Unrestricted),
            "inline_everyone" | "everyone" => Some(Self::InlineEveryone),
            _ => None,
        }
    }
}

/// Security manager for command access control
pub struct Security {
    /// Database reference
    db: Database,
    /// Owner user IDs
    owners: HashSet<i64>,
    /// Blacklisted users
    blacklist: HashSet<i64>,
    /// Command-specific security overrides
    command_security: HashMap<String, SecurityLevel>,
}

impl Security {
    pub fn new(db: Database) -> Self {
        let owners: HashSet<i64> = db
            .get_typed::<Vec<i64>>("security", "owners")
            .ok()
            .flatten()
            .unwrap_or_default()
            .into_iter()
            .collect();

        let blacklist: HashSet<i64> = db
            .get_typed::<Vec<i64>>("security", "blacklist")
            .ok()
            .flatten()
            .unwrap_or_default()
            .into_iter()
            .collect();

        let command_security: HashMap<String, SecurityLevel> = db
            .get_typed("security", "command_security")
            .ok()
            .flatten()
            .unwrap_or_default();

        info!(
            "Security initialized: {} owners, {} blacklisted, {} command overrides",
            owners.len(),
            blacklist.len(),
            command_security.len()
        );

        Self {
            db,
            owners,
            blacklist,
            command_security,
        }
    }

    /// Add an owner
    pub fn add_owner(&mut self, user_id: i64) {
        self.owners.insert(user_id);
        self.save_owners();
    }

    /// Remove an owner
    pub fn remove_owner(&mut self, user_id: i64) {
        self.owners.remove(&user_id);
        self.save_owners();
    }

    /// Check if user is owner
    pub fn is_owner(&self, user_id: i64) -> bool {
        self.owners.contains(&user_id)
    }

    /// Blacklist a user
    pub fn blacklist_add(&mut self, user_id: i64) {
        self.blacklist.insert(user_id);
        self.save_blacklist();
    }

    /// Unblacklist a user
    pub fn blacklist_remove(&mut self, user_id: i64) {
        self.blacklist.remove(&user_id);
        self.save_blacklist();
    }

    /// Check if user is blacklisted
    pub fn is_blacklisted(&self, user_id: i64) -> bool {
        self.blacklist.contains(&user_id)
    }

    /// Set custom security level for a command
    pub fn set_command_security(&mut self, command: &str, level: SecurityLevel) {
        self.command_security.insert(command.to_string(), level);
        self.save_command_security();
    }

    /// Get effective security level for a command
    pub fn get_command_security(&self, command: &str, default: SecurityLevel) -> SecurityLevel {
        self.command_security
            .get(command)
            .copied()
            .unwrap_or(default)
    }

    /// Check if user can execute a command at the given security level
    pub fn can_execute(
        &self,
        user_id: i64,
        chat_id: i64,
        level: SecurityLevel,
    ) -> bool {
        // Owner bypasses all checks
        if self.is_owner(user_id) {
            return true;
        }

        // Blacklisted users can't do anything
        if self.is_blacklisted(user_id) {
            return false;
        }

        match level {
            SecurityLevel::Owner => false,
            SecurityLevel::GroupAdmin => {
                // TODO: Check if user is group admin via Telegram API
                false
            }
            SecurityLevel::GroupMember => {
                // TODO: Check if user is member of the group
                true
            }
            SecurityLevel::Pm => {
                // In PM, allow if it's a private chat
                chat_id > 0
            }
            SecurityLevel::Unrestricted => true,
            SecurityLevel::InlineEveryone => true,
        }
    }

    fn save_owners(&self) {
        let owners: Vec<i64> = self.owners.iter().copied().collect();
        let _ = self.db.set_typed("security", "owners", &owners);
    }

    fn save_blacklist(&self) {
        let blacklist: Vec<i64> = self.blacklist.iter().copied().collect();
        let _ = self.db.set_typed("security", "blacklist", &blacklist);
    }

    fn save_command_security(&self) {
        let _ = self.db.set_typed("security", "command_security", &self.command_security);
    }
}
