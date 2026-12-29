# Chirper on Laravel for Rust

This is a port of [Chirper](https://github.com/laravel/bootcamp), the demo application of the Laravel Bootcamp, from Laravel 12 (PHP) to [Laravel for Rust](https://github.com/laravel/rust) 0.7.0, the official framework.

This port is unofficial. Laravel did not make it and does not endorse it. Laravel for Rust is a public beta: releases before 1.0 can include breaking changes.

An earlier port, [chirper-rs](https://github.com/D-Nations/chirper-rs), uses axum, Askama and sqlx and not this framework.

## What moved, and to where

| PHP original | This port |
| --- | --- |
| `routes/web.php` | `src/routes/web.rs`: the same routes, groups and guards |
| `ChirpController`, `Auth/*` controllers | `src/http/handlers/chirps.rs`, `src/http/handlers/auth.rs` |
| Owner check in three controller methods | One policy: `src/policies/chirp.rs` |
| `$request->validate([...])` | Typed input structs with `#[validate(...)]` |
| Eloquent models | `src/models/` |
| Migrations | `database/migrations/`: the same file names, on purpose (see below) |
| Blade views | Jinja views in `resources/views/`, made by `parity/convert_blade.py` |
| `chirps:delete-all` command | `src/console/delete_all_chirps.rs` |
| Tailwind, Vite, axios | Not changed, except the folders that Tailwind scans |

## Run it

You need Rust 1.99 or later and Node.js.

```bash
cp .env.example .env
npm ci && npm run build
cargo run -- key:generate
cargo run -- migrate
cargo run                 # http://127.0.0.1:8000
cargo test
```

## How we compared the two applications

Original: `laravel/bootcamp` at commit `b78edf5`. Its lock file has Laravel 12.25.0 with a later Symfony console package, and `php artisan` stops with an error. We updated only `laravel/framework` and the packages that it needs, to 12.56.0. PHP was 8.3.6, on the PHP development server. The Rust application was a release build. Both used SQLite, `APP_DEBUG=false` and bcrypt cost 4, to make the tests quick. The default cost in both applications stays 12.

**1. The same 135 requests to both (`parity/run.py`).** After each request the tool compares the status, the redirect, the page after the redirect, and the `users` and `chirps` rows. It compares pages as parsed HTML: each tag, attribute and text. Before the comparison it removes the CSRF token, the host name, the Vite tags, and the exact number of seconds in "N seconds ago". It treats "just now" as equal to "0 seconds ago".

Result: 105 were the same. 30 were different for reasons that the next section lists. None were different for an unknown reason.

The first release run also showed 22 differences in the order of chirps. The two requests had fallen in different seconds, so chirps with equal times were not the same ones in each database. The tool now gives each chirp its own time. `parity/ties.py` shows that both applications use the same order when times are equal.

**2. Screenshots in Chromium (`parity/shots.cjs`).** The script fills in the forms and clicks the buttons in both applications: errors, sign in, post, delete, sign out. It takes 7 screenshots at two widths (1280 and 390 pixels). All 14 pairs were identical, byte for byte, in six runs in a row. Earlier runs sometimes differed on the sign-in page, because the label of the email field was still moving. The script now waits for it to stop. The success message is hidden in the screenshots because it fades; the script compares its text. The test computer had no access to the font and avatar hosts, so both applications used a fallback font and a plain avatar. DaisyUI came from npm (5.8.3) and not from the CDN.

**3. One database for both (`parity/takeover.py`).** PHP makes the database, registers three people and posts. Then the Rust port starts on the same file.

- The port sees the PHP migrations as already run, because the table format and the file names are the same.
- All three people sign in with their PHP passwords, and the stored hashes do not change.
- Each application reads the rows of the other. A person who registers in Rust can sign in to PHP.
- Sessions and "remember me" cookies do not move. **Everyone must sign in again one time.**

**4. Relative dates (`parity/ages.py`).** For 51 ages from 0 seconds to 3,000 days, 48 texts were the same. The 3 others were 0 seconds ("just now") and two dates in the future ("in 1 minute", not "1 minute from now").

**5. Tests of the port (`cargo test`).** 7 tests cover the feed, posting, the owner rule, registration and sign-in.

## Known differences

| Situation | PHP | This port |
| --- | --- | --- |
| Missing or wrong CSRF token | 419 | 403, a framework decision |
| More than 5 wrong sign-ins in a minute | No limit | The framework makes the visitor wait |
| New password of more than 72 bytes | Accepted; bcrypt ignores the rest | Refused with a message |
| `name[]=x` in place of `name=x` | The next page is a 500 error | A normal validation message |
| Zero-width characters at the ends of a chirp | Removed | Kept, so a chirp can look empty |
| Unusual email addresses, such as `a@[127.0.0.1]` | Accepted | Refused |
| Address `/chirps/1.0/edit` | Finds chirp 1 on SQLite | 404 |
| Titles of error pages, JSON text for a missing chirp | "Not Found" / names the PHP model class | "404 Not Found" / "Not Found" |
| Response headers | None added | `X-Frame-Options`, `X-Content-Type-Options`, `X-Request-Id` |
| Factory users | Have a random remember token | Have none |

## What we did not test

- MySQL and PostgreSQL. Only SQLite was used.
- Speed, memory, and container scans. This README makes no claim about them.
- Queues, mail, broadcasting, file storage. Chirper does not use them.
- Browsers other than Chromium.

The comparison tools expect the original in `../original` (port 8001) and this port on port 8002. Set `PARITY_ROOT` for a different folder. They delete the rows in both databases.

## Licence

MIT, see `LICENSE.md`. The views and assets come from `laravel/bootcamp`, whose `composer.json` states MIT. The Laravel and Chirper logos belong to Laravel. They are here only so that the two applications can be compared.
