# Marbles

A minimal issue tracker CLI for AI agents. Track tasks as a simple CSV file with no database overhead. Built for multi-agent workflows with dependency tracking.

## Features

- CSV-based storage (.marbles/marbles.csv)
- Multi-agent aware with identity tracking
- Task dependencies and blockers
- Priority levels (P0, P1, P2, etc)
- Status tracking (open, in_progress, closed)
- Audit trail (who created, who closed, timestamps)

## Installation

```bash
cargo build --release
```

Binary name: `mb`

## Typical Workflow

1. Set your identity (once per agent):
   ```bash
   mb set-agent <your_name>
   ```

2. See what's not blocked:
   ```bash
   mb ready
   ```

3. Create a new task:
   ```bash
   mb create "Task title" -d "description"
   ```

4. Mark dependencies if needed:
   ```bash
   mb dep <child_id> <parent_id>
   ```

5. Complete when done:
   ```bash
   mb close <id>
   ```

## Commands

### Setup
- `set-agent <name>` - Store your agent identity
- `get-agent` - Show current agent

### Core
- `ready` - List unblocked open tasks (sorted by priority)
- `create <title> [-d DESC] [-p PRIORITY]` - New task (auto-assigned to you)
- `close [id ...]` - Close one or more tasks

### Navigation
- `show <id>` - Task details with assignment and timestamps
- `list [--status S] [--priority P]` - Filter all tasks

### Dependencies
- `dep <child> <parent>` - Mark task as blocked (child waits for parent)

### Management
- `reopen <id>` - Reopen a closed task
- `assign <id> <agent>` - Reassign to another agent
- `update <id> <field> <value>` - Edit description or priority

## Data Storage

All task data lives in `.marbles/marbles.csv` - a simple CSV file. Commit it to your repo. Agent identity stored in `.marbles/agent`.

## Key Facts

- **Storage** → `.marbles/marbles.csv` (add to git)
- **Identity** → Stored in `.marbles/agent` (fallback: $USER env var)
- **Priorities** → 0 (P0), 1 (P1), 2 (P2), etc
- **Status** → open, in_progress, closed
- **Auto-assign** → You're the assignee when you create
- **Auto-audit** → closed_by field tracks who completed tasks
- **Blockers** → dep creates dependency graph, ready filters out blocked tasks
