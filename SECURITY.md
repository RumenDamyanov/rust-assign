# Security Policy

## Supported versions

| Version | Rust | Supported |
| --- | --- | --- |
| 0.1.0-beta.1 | 1.85+ | Yes |

## What this crate does

`solve` reads the cost table you pass in memory. It does not open files, listen on a socket, or fetch a URL. A side longer than 2048 is rejected before the square working table is allocated. A total that does not fit in the cost type is returned as an error.

## Reporting a vulnerability

Email **contact@rumenx.com**. Do not open a public GitHub issue for a security report.

Include what you found, how to reproduce it, and the impact you see. We aim to acknowledge the report within two business days.
