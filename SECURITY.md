# Security Policy — IRSYADS Digital Ecosystem

## Public Repository Rules (Zero Secrets)

Because the primary `irsyads` monorepo is **public** to support unrestricted CI/CD on GitHub Actions:

1. **Never commit secrets**: API keys, passwords, private keys, `.env` files, `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` (for private ops), database connection strings, or service-role keys must never be committed.
2. **Keep private and production data out of Git**: The owner approved the public portfolio content and portrait in this bundle. Student records, exam answers, financial records (`wallet`), private notes, or database dumps are strictly forbidden in this repository.
3. **Authentication & Authorisation**: All sensitive endpoints must enforce authentication via IRSYADS ID, role-based access control (RBAC), least privilege, and MFA for administrators.
4. **Data Isolation**: Personal financial data (`wallet.irsyads.com`) and examination integrity data (`exam.irsyads.com`) must remain logically isolated from institutional and public domains.

## Reporting a Vulnerability

Please report security issues privately to the repository owner (`irsyadskhoeir@gmail.com`) rather than opening a public GitHub issue.
