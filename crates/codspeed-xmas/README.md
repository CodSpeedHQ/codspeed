# codspeed-xmas

CLI for CodSpeed's [xMas Performance Challenge](https://xmas.codspeed.io): download the contest
projects, make them faster, submit your changes.

## Install

macOS and Linux:

```sh
curl -fsSL https://xmas.codspeed.io/install.sh | sh
```

Windows (PowerShell or cmd):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://xmas.codspeed.io/install.ps1 | iex"
```

`git` must be installed. The installers also add `xmas`, a shorter name for `codspeed-xmas`.

## Usage

```sh
codspeed-xmas init [PROJECT]...   # download projects into ./<project> (prompts when none given)
cd <project>
codspeed-xmas status              # list the files that would be submitted
codspeed-xmas diff                # print the patch that would be submitted (diff > changes.patch to save it)
codspeed-xmas submit              # submit your changes
codspeed-xmas submissions         # list your submissions and their status
codspeed-xmas guide               # recall what you can change, what is not allowed, how to run the benchmarks and submit
```

A project is named by its slug or its repository: `codspeed-xmas init pydantic/monty` and
`codspeed-xmas init monty` download the same project.

The first command that needs it opens your browser to log in with your CodSpeed account.

## Backends

Point the CLI at other backends with:

- `CODSPEED_API_URL`: CodSpeed GraphQL API (default `https://gql.codspeed.io/`)
- `CODSPEED_XMAS_API_URL`: xmas backend (default `https://xmas.codspeed.io`)
- `VERCEL_AUTOMATION_BYPASS_SECRET`: sent as `x-vercel-protection-bypass` to reach a protected Vercel
  preview deployment of the backend

Releases are described in the repository's [CONTRIBUTING.md](../../CONTRIBUTING.md#releasing-codspeed-xmas).
