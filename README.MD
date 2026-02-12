# Seedly

Seedly is a lightweight and fast CLI tool written in Rust for bootstrapping projects from reusable templates.

It allows you to:

- Create new projects from predefined templates
- Manage template paths locally
- Store configuration in a simple TOML file
- Quickly scaffold projects with minimal setup

Seedly is designed to be minimal, fast, and dependency-light — giving you a clean workflow without unnecessary complexity.

## Features

- ⚡ Fast and lightweight (written in Rust)
- 📁 Recursive directory template copying
- 🗂 Local template management
- 📝 TOML-based configuration
- 🎨 ANSI gradient CLI output

## Example

```bash
seedly add web-template ~/templates/web
seedly list
seedly new web-template my-new-project
