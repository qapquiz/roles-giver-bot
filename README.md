# Roles Giver Bot

A Discord bot that assigns a verification role to users who react with ✅ to a specific message.

## Prerequisites

- Rust (edition 2024)
- A Discord bot token

## Installation

1. Clone the repository.
2. Run `cargo build` to build the project.

## Configuration

Create a `.env` file based on `.env.example` with the following variables:

- `DISCORD_TOKEN`: Your Discord bot token
- `VERIFY_MESSAGE_ID`: The ID of the message users should react to
- `VERIFY_ROLE_ID`: The ID of the role to assign upon verification

## Running

Run the bot with:

```bash
cargo run
```

The bot will listen for ✅ reactions on the specified message and assign the verification role to the reacting user.