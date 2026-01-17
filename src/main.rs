use anyhow::{anyhow, Result};
use chrono::Utc;
use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone)]
struct Issue {
    id: String,
    title: String,
    description: String,
    status: String,
    priority: u8,
    requestor: String,
    assignee: String,
    closed_by: String,
    created_at: String,
    updated_at: String,
    blocks: Vec<String>,
    blocked_by: Vec<String>,
}

// CSV row format
#[derive(Debug, Serialize, Deserialize)]
struct IssueRow {
    id: String,
    title: String,
    description: String,
    status: String,
    priority: u8,
    requestor: String,
    assignee: String,
    closed_by: String,
    created_at: String,
    updated_at: String,
    blocks: String,
    blocked_by: String,
}

impl From<Issue> for IssueRow {
    fn from(issue: Issue) -> Self {
        IssueRow {
            id: issue.id,
            title: issue.title,
            description: issue.description,
            status: issue.status,
            priority: issue.priority,
            requestor: issue.requestor,
            assignee: issue.assignee,
            closed_by: issue.closed_by,
            created_at: issue.created_at,
            updated_at: issue.updated_at,
            blocks: issue.blocks.join("|"),
            blocked_by: issue.blocked_by.join("|"),
        }
    }
}

impl From<IssueRow> for Issue {
    fn from(row: IssueRow) -> Self {
        Issue {
            id: row.id,
            title: row.title,
            description: row.description,
            status: row.status,
            priority: row.priority,
            requestor: row.requestor,
            assignee: row.assignee,
            closed_by: row.closed_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
            blocks: if row.blocks.is_empty() {
                Vec::new()
            } else {
                row.blocks.split('|').map(|s| s.to_string()).collect()
            },
            blocked_by: if row.blocked_by.is_empty() {
                Vec::new()
            } else {
                row.blocked_by.split('|').map(|s| s.to_string()).collect()
            },
        }
    }
}

struct Marbles {
    data_file: PathBuf,
}

impl Marbles {
    fn new() -> Result<Self> {
        let data_dir = PathBuf::from(".marbles");
        fs::create_dir_all(&data_dir)?;

        let data_file = data_dir.join("marbles.csv");
        if !data_file.exists() {
            Self::init_file(&data_file)?;
        }

        Ok(Marbles { data_file })
    }

    fn init_file(path: &PathBuf) -> Result<()> {
        fs::write(
            path,
            "id,title,description,status,priority,requestor,assignee,closed_by,created_at,updated_at,blocks,blocked_by\n",
        )?;
        Ok(())
    }

    fn read_issues(&self) -> Result<Vec<Issue>> {
        let file = fs::File::open(&self.data_file)?;
        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .from_reader(file);

        let mut issues = Vec::new();
        for result in reader.deserialize() {
            let row: IssueRow = result?;
            issues.push(Issue::from(row));
        }

        Ok(issues)
    }

    fn write_issues(&self, issues: &[Issue]) -> Result<()> {
        let mut writer = csv::Writer::from_path(&self.data_file)?;

        for issue in issues {
            let row: IssueRow = issue.clone().into();
            writer.serialize(row)?;
        }
        writer.flush()?;
        Ok(())
    }

    fn gen_id(&self) -> String {
        format!("m-{}", Uuid::new_v4().to_string()[0..4].to_string())
    }

    fn get_current_user() -> String {
        // Try .marbles/agent file first (for agent identification)
        if let Ok(agent) = fs::read_to_string(".marbles/agent") {
            let agent = agent.trim().to_string();
            if !agent.is_empty() {
                return agent;
            }
        }
        // Fall back to $USER env var
        env::var("USER").unwrap_or_else(|_| "unknown".to_string())
    }

    fn create(&self, title: &str, description: &str, priority: u8) -> Result<String> {
        let mut issues = self.read_issues()?;
        let id = self.gen_id();
        let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let requestor = Self::get_current_user();

        let issue = Issue {
            id: id.clone(),
            title: title.to_string(),
            description: description.to_string(),
            status: "open".to_string(),
            priority,
            requestor: requestor.clone(),
            assignee: requestor,
            closed_by: String::new(),
            created_at: now.clone(),
            updated_at: now,
            blocks: Vec::new(),
            blocked_by: Vec::new(),
        };

        issues.push(issue);
        self.write_issues(&issues)?;
        println!("Created: {}", id);

        Ok(id)
    }

    fn ready(&self) -> Result<()> {
        let issues = self.read_issues()?;
        let mut ready: Vec<_> = issues
            .iter()
            .filter(|i| i.status == "open" && i.blocked_by.is_empty())
            .collect();

        if ready.is_empty() {
            println!("No ready issues.");
            return Ok(());
        }

        ready.sort_by_key(|i| i.priority);

        println!("Ready issues ({}):", ready.len());
        for issue in ready {
            println!("  {} [P{}] {}", issue.id, issue.priority, issue.title);
        }

        Ok(())
    }

    fn show(&self, issue_id: &str) -> Result<()> {
        let issues = self.read_issues()?;
        let issue = issues
            .iter()
            .find(|i| i.id == issue_id)
            .ok_or_else(|| anyhow!("Issue {} not found", issue_id))?;

        println!("\n{}: {}", issue.id, issue.title);
        println!("  Status: {}", issue.status);
        println!("  Priority: P{}", issue.priority);
        if !issue.description.is_empty() {
            println!("  Description: {}", issue.description);
        }
        println!("  Requestor: {}", issue.requestor);
        if !issue.assignee.is_empty() {
            println!("  Assignee: {}", issue.assignee);
        }
        if !issue.closed_by.is_empty() {
            println!("  Closed by: {}", issue.closed_by);
        }
        println!("  Created: {}", issue.created_at);
        println!("  Updated: {}", issue.updated_at);

        if !issue.blocks.is_empty() {
            println!("  Blocks: {}", issue.blocks.join(", "));
        }
        if !issue.blocked_by.is_empty() {
            println!("  Blocked by: {}", issue.blocked_by.join(", "));
        }

        Ok(())
    }

    fn dep(&self, child_id: &str, parent_id: &str) -> Result<()> {
        let mut issues = self.read_issues()?;

        let child_idx = issues
            .iter()
            .position(|i| i.id == child_id)
            .ok_or_else(|| anyhow!("Error: {} not found", child_id))?;

        let parent_idx = issues
            .iter()
            .position(|i| i.id == parent_id)
            .ok_or_else(|| anyhow!("Error: {} not found", parent_id))?;

        if !issues[parent_idx].blocks.contains(&child_id.to_string()) {
            issues[parent_idx].blocks.push(child_id.to_string());
        }

        if !issues[child_idx].blocked_by.contains(&parent_id.to_string()) {
            issues[child_idx].blocked_by.push(parent_id.to_string());
        }

        self.write_issues(&issues)?;
        println!("Linked: {} depends on {}", child_id, parent_id);

        Ok(())
    }

    fn close(&self, issue_ids: &[&str]) -> Result<()> {
        let mut issues = self.read_issues()?;
        let closer = Self::get_current_user();
        let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let mut closed_count = 0;

        for issue_id in issue_ids {
            if let Some(issue) = issues.iter_mut().find(|i| i.id == *issue_id) {
                issue.status = "closed".to_string();
                issue.closed_by = closer.clone();
                issue.updated_at = now.clone();
                closed_count += 1;
            } else {
                eprintln!("Warning: Issue {} not found", issue_id);
            }
        }

        // Remove closed issues from blocked_by of other issues
        let closed_ids: Vec<String> = issue_ids.iter().map(|s| s.to_string()).collect();
        for issue in issues.iter_mut() {
            issue.blocked_by.retain(|id| !closed_ids.contains(id));
            issue.blocks.retain(|id| !closed_ids.contains(id));
        }

        if closed_count == 0 {
            return Err(anyhow!("No issues closed"));
        }

        self.write_issues(&issues)?;
        if closed_count == 1 {
            println!("Closed: {}", issue_ids[0]);
        } else {
            println!("Closed {} issues", closed_count);
        }

        Ok(())
    }

    fn reopen(&self, issue_id: &str) -> Result<()> {
        let mut issues = self.read_issues()?;
        let issue = issues
            .iter_mut()
            .find(|i| i.id == issue_id)
            .ok_or_else(|| anyhow!("Issue {} not found", issue_id))?;

        issue.status = "open".to_string();
        issue.updated_at = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);

        self.write_issues(&issues)?;
        println!("Reopened: {}", issue_id);

        Ok(())
    }

    fn list(&self, status_filter: Option<&str>, priority_filter: Option<u8>) -> Result<()> {
        let issues = self.read_issues()?;
        let mut filtered: Vec<_> = issues
            .iter()
            .filter(|i| {
                if let Some(status) = status_filter {
                    if i.status != status {
                        return false;
                    }
                }
                if let Some(priority) = priority_filter {
                    if i.priority != priority {
                        return false;
                    }
                }
                true
            })
            .collect();

        if filtered.is_empty() {
            println!("No issues found.");
            return Ok(());
        }

        filtered.sort_by_key(|i| (i.priority, &i.id));

        println!("Issues ({}):", filtered.len());
        for issue in filtered {
            let blocked = if issue.blocked_by.is_empty() { "" } else { " [blocked]" };
            println!(
                "  {} [{}] [P{}] {}{}",
                issue.id, issue.status.chars().next().unwrap_or('?'), issue.priority, issue.title, blocked
            );
        }

        Ok(())
    }

    fn update(&self, issue_id: &str, field: &str, value: &str) -> Result<()> {
        let mut issues = self.read_issues()?;
        let issue = issues
            .iter_mut()
            .find(|i| i.id == issue_id)
            .ok_or_else(|| anyhow!("Issue {} not found", issue_id))?;

        match field {
            "description" => issue.description = value.to_string(),
            "priority" => issue.priority = value.parse()?,
            _ => {
                return Err(anyhow!(
                    "Cannot update '{}'. Editable fields: description, priority\n\
                     Use dedicated commands for:\n  \
                     - status: use 'close' or 'reopen'\n  \
                     - assignee: use 'assign'\n  \
                     - title: immutable (close and create new issue instead)",
                    field
                ));
            }
        }

        issue.updated_at = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        self.write_issues(&issues)?;
        println!("Updated: {} {} = {}", issue_id, field, value);

        Ok(())
    }

    fn assign(&self, issue_id: &str, assignee: &str) -> Result<()> {
        let mut issues = self.read_issues()?;
        let issue = issues
            .iter_mut()
            .find(|i| i.id == issue_id)
            .ok_or_else(|| anyhow!("Issue {} not found", issue_id))?;

        issue.assignee = assignee.to_string();
        issue.updated_at = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);

        self.write_issues(&issues)?;
        println!("Assigned: {} to {}", issue_id, assignee);

        Ok(())
    }

    fn set_agent(&self, agent_name: &str) -> Result<()> {
        fs::write(self.data_file.parent().unwrap().join("agent"), agent_name)?;
        println!("Agent set to: {}", agent_name);
        Ok(())
    }

    fn get_agent(&self) -> Result<()> {
        let agent = Self::get_current_user();
        println!("Current agent: {}", agent);
        Ok(())
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 || args.get(1).map(|s| s.as_str()) == Some("--help") || args.get(1).map(|s| s.as_str()) == Some("-h") {
        eprintln!("marbles - Minimal issue tracker CLI tailored for AI Agents");
        eprintln!();
        eprintln!("Track tasks as a simple CSV file (.marbles/marbles.csv). Multi-agent aware.");
        eprintln!("No database. No bloat. Just blockers and your work.");
        eprintln!();
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!();
        eprintln!("TYPICAL WORKFLOW");
        eprintln!();
        eprintln!("  Step 1: mb set-agent <your_name>          (run once per agent)");
        eprintln!("  Step 2: mb ready                          (see what's not blocked)");
        eprintln!("  Step 3: mb create \"Task title\" -d \"description\"");
        eprintln!("  Step 4: mb dep <child> <parent>           (if it's blocked)");
        eprintln!("  Step 5: mb close <id>                     (when done)");
        eprintln!();
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!();
        eprintln!("SETUP (run once)");
        eprintln!("  set-agent <name>                    Store your agent identity");
        eprintln!("  get-agent                           Show current agent");
        eprintln!();
        eprintln!("CORE (day-to-day)");
        eprintln!("  ready                               What's not blocked? (start here)");
        eprintln!("  create <title> [-d DESC] [-p PRIO]  New task (auto-assigned to you)");
        eprintln!("  close [id ...]                      Done (closes one or many)");
        eprintln!();
        eprintln!("NAVIGATION");
        eprintln!("  show <id>                           Task details + who's doing it");
        eprintln!("  list [--status S] [--priority P]    Filter all tasks");
        eprintln!();
        eprintln!("DEPENDENCIES");
        eprintln!("  dep <child> <parent>                Mark blocker (child waits for parent)");
        eprintln!();
        eprintln!("MANAGEMENT");
        eprintln!("  reopen <id>                         Reopen closed task");
        eprintln!("  assign <id> <agent>                 Reassign to another agent");
        eprintln!("  update <id> <field> <value>         Edit field (title, status, priority)");
        eprintln!();
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!();
        eprintln!("KEY FACTS");
        eprintln!();
        eprintln!("  Storage      → .marbles/marbles.csv (just add to git)");
        eprintln!("  Identity     → Stored in .marbles/agent (fallback: $USER)");
        eprintln!("  Priorities   → 0 (P0), 1 (P1), 2 (P2), etc");
        eprintln!("  Status       → open or closed (no in_progress state)");
        eprintln!("  Auto-assign  → When you create, you're the assignee");
        eprintln!("  Auto-audit   → closed_by tracked for accountability");
        eprintln!("  Blockers     → dep creates dependency graph; closing unblocks dependents");
        eprintln!();
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!();
        eprintln!("EXAMPLES");
        eprintln!();
        eprintln!("  mb set-agent claude");
        eprintln!("  mb create \"Fix login bug\" -d \"Users cannot log in\" -p 0");
        eprintln!("  mb create \"Add tests\"");
        eprintln!("  mb dep m-a1b2 m-c3d4");
        eprintln!("  mb close m-a1b2");
        eprintln!("  mb list --status open");
        eprintln!();
        eprintln!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        eprintln!();
        std::process::exit(1);
    }

    let m = Marbles::new()?;
    let cmd = &args[1];

    match cmd.as_str() {
        "ready" => m.ready()?,
        "list" => {
            let mut status = None;
            let mut priority = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--status" => {
                        if i + 1 < args.len() {
                            status = Some(args[i + 1].as_str());
                            i += 2;
                        } else {
                            return Err(anyhow!("--status requires a value"));
                        }
                    }
                    "--priority" => {
                        if i + 1 < args.len() {
                            priority = Some(args[i + 1].parse()?);
                            i += 2;
                        } else {
                            return Err(anyhow!("--priority requires a value"));
                        }
                    }
                    _ => return Err(anyhow!("Unknown flag: {}", args[i])),
                }
            }
            m.list(status, priority)?;
        }
        "create" => {
            if args.len() < 3 {
                return Err(anyhow!("Usage: marbles create <title> [-d DESC] [-p PRIORITY]"));
            }
            let title = &args[2];
            let mut description = String::new();
            let mut priority = 1u8;
            let mut i = 3;

            while i < args.len() {
                match args[i].as_str() {
                    "-d" => {
                        if i + 1 < args.len() {
                            description = args[i + 1].to_string();
                            i += 2;
                        } else {
                            return Err(anyhow!("-d requires a value"));
                        }
                    }
                    "-p" => {
                        if i + 1 < args.len() {
                            priority = args[i + 1].parse()?;
                            i += 2;
                        } else {
                            return Err(anyhow!("-p requires a value"));
                        }
                    }
                    _ => return Err(anyhow!("Unknown flag: {}", args[i])),
                }
            }
            m.create(title, &description, priority)?;
        }
        "show" => {
            if args.len() < 3 {
                return Err(anyhow!("Usage: marbles show <id>"));
            }
            m.show(&args[2])?;
        }
        "dep" => {
            if args.len() < 4 {
                return Err(anyhow!("Usage: marbles dep <child> <parent>"));
            }
            m.dep(&args[2], &args[3])?;
        }
        "close" => {
            if args.len() < 3 {
                return Err(anyhow!("Usage: marbles close [id ...]"));
            }
            let ids: Vec<&str> = args[2..].iter().map(|s| s.as_str()).collect();
            m.close(&ids)?;
        }
        "reopen" => {
            if args.len() < 3 {
                return Err(anyhow!("Usage: marbles reopen <id>"));
            }
            m.reopen(&args[2])?;
        }
        "update" => {
            if args.len() < 5 {
                return Err(anyhow!("Usage: marbles update <id> <field> <value>"));
            }
            m.update(&args[2], &args[3], &args[4])?;
        }
        "assign" => {
            if args.len() < 4 {
                return Err(anyhow!("Usage: marbles assign <id> <agent>"));
            }
            m.assign(&args[2], &args[3])?;
        }
        "set-agent" => {
            if args.len() < 3 {
                return Err(anyhow!("Usage: marbles set-agent <name>"));
            }
            m.set_agent(&args[2])?;
        }
        "get-agent" => {
            m.get_agent()?;
        }
        _ => return Err(anyhow!("Unknown command: {}", cmd)),
    }

    Ok(())
}
