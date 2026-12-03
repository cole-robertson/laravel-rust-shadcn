# Laravel Rust + React + shadcn/ui starter kit

Based on Laravel's official [laravel-rust-flux-react](https://github.com/laravel/laravel-rust-flux-react) starter kit, built for [shadcn/ui](https://ui.shadcn.com) instead of Flux, on shadcn's [UI SDK](https://ui-sdk.dev) base. Unofficial: not made or endorsed by Laravel, shadcn or Vercel.

A minimal Laravel for Rust application with registration, login, logout, and password reset, built with Inertia, React, and shadcn/ui on Vercel Labs' UI SDK primitives (`ui-sdk-nova` style, lucide icons). The dashboard uses shadcn's sidebar, which collapses to icons on desktop and slides out as a sheet on phones.

## What's in this kit

The Rust backend is the official kit's, unchanged. The frontend is built on shadcn/ui:

- **Components:** `resources/js/components/ui/` holds 17 shadcn/ui components added with the shadcn CLI on the UI SDK base (`npx shadcn@latest init --base ui-sdk`; `components.json` is included), so `npx shadcn@latest add <name>` adds more on the same base. They're your source to edit.
- **UI SDK base:** the components wrap `@ui-sdk/react` parts instead of Radix. Compose with the `render` prop (`<Button render={<Link href="/dashboard" />}>`), not `asChild`. UI SDK is in beta, so `@ui-sdk/*` is pinned to an exact version.
- **Forms:** `resources/js/components/form-field.tsx` has `TextField`, `PasswordField` and `SubmitButton` for Inertia `<Form>`s. Fields show the server's validation error for their `name` and set `aria-invalid`; the submit button shows a spinner while the form processes.
- **Accessibility:** the active sidebar link sets `aria-current="page"`, the sidebar sits in a navigation landmark, muted colours pass WCAG AA contrast, and the user menu doesn't hide the page from screen readers. axe (WCAG 2.1 AA) reports no violations on login, the dashboard or the open user menu.
- **Bundle size** (gzipped, first load): login 151 KB of JS, the dashboard 190 KB. CSS is 13 KB. The Radix base was 134 KB and 162 KB.
- **Look:** shadcn's neutral theme with the system font stack.

## Agent skills

The kit is set up for coding agents. `AGENTS.md` (and `CLAUDE.md`, which includes it) points them at these skills:

- **Laravel for Rust**, shipped in `.agents/skills/` from [the official kit](https://github.com/laravel/laravel-rust-flux-react/tree/main/.agents/skills):
  - [`writing-laravel-rust-apps`](.agents/skills/writing-laravel-rust-apps/SKILL.md): finds the installed framework's Markdown docs, handlers, models, validation and queues.
  - [`testing-laravel-rust-apps`](.agents/skills/testing-laravel-rust-apps/SKILL.md): feature tests, fakes and direct tests.
  - [`inertia-frontend`](.agents/skills/inertia-frontend/SKILL.md): Inertia v3, React and TypeScript pages. Adapted here for shadcn/ui.
- **shadcn/ui**: the official [`shadcn` skill](https://github.com/shadcn-ui/ui/tree/main/skills/shadcn) teaches agents the CLI, composition rules, forms and theming.
- **UI SDK**: the official [`ui-sdk` skill](https://github.com/vercel-labs/ui/tree/main/packages/core/skills/ui-sdk) covers the primitives under the components: parts, the `render` prop, state attributes, menus, popups and forms. UI SDK also ships its docs as Markdown in the package (`node_modules/@ui-sdk/react/docs/llms.txt`), matched to the installed version.
- **React**: Vercel's [`vercel-react-best-practices`](https://github.com/vercel-labs/agent-skills/tree/main/skills/react-best-practices) skill.

Install all three with:

```shell
npx skills@latest add shadcn-ui/ui --skill shadcn
npx skills@latest add vercel-labs/ui --skill ui-sdk
npx skills@latest add vercel-labs/agent-skills --skill vercel-react-best-practices
```

**Verified** with Rust 1.99.1 and Postgres 18:
- `cargo test`, `cargo fmt --check` and `cargo clippy -D warnings` pass.
- `tsc`, `vp check` and `vp build` pass.
- A Playwright run (register, log out, log in with a wrong then right password, reset a password, the phone sidebar and user menu, axe) passes. The Playwright specs aren't included in this repo.

## Getting Started

You'll need [Rust](https://rustup.rs), [Node.js](https://nodejs.org), and the new Laravel CLI. Install the CLI on macOS or Linux:

```shell
curl -fsSL https://laravel.com/install.sh | sh
```

On Windows, run the PowerShell installer instead:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

Open a new terminal, and check that `laravel --version` prints `Laravel CLI`. If you use [Laravel Herd](https://herd.laravel.com), which ships its own `laravel` command, make sure `~/.laravel/bin` comes first on your `PATH`.

Then, from the project's directory, install the frontend dependencies, create your `.env` file and application key, set up the database, and start the server, queue worker, and Vite together:

```shell
npm install
cp .env.example .env
laravel key:generate
laravel migrate:fresh
laravel dev
```

The application uses PostgreSQL by default. Before migrating, point `DATABASE_URL` in your `.env` file at an existing database.

## Learning Laravel for Rust

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## License

MIT. See `LICENSE.md`; the original copyright is Laravel Holdings Inc. shadcn/ui components and UI SDK are MIT-licensed.
