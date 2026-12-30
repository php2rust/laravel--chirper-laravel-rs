<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# Chirper on Laravel for Rust

[Case study](https://php2rust.io/en/case-studies/chirper-laravel-rust)

This is a port of [Chirper](https://github.com/laravel/bootcamp), the demo application of the Laravel Bootcamp, from Laravel 12 (PHP) to [Laravel for Rust](https://github.com/laravel/rust) 0.7.0, the official framework.

This port is unofficial. Laravel did not make it and does not endorse it. Laravel for Rust is a public beta: releases before 1.0 can include breaking changes.

There are two ports of the same demo, so that you can compare them. The other port, [laravel--chirper-axum-rs](https://github.com/php2rust/laravel--chirper-axum-rs), uses axum, Askama and rusqlite and not this framework. The section "Compared with the axum port" gives the speed of both.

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

## Speed, memory and container scan

Measured on 2026-12-29. All the files are in `bench/`, and each run is in `bench/load-results.json`.

**Method.** One cloud computer with 4 virtual CPUs (Intel Xeon, 2.60 GHz). Each application ran alone, in a container with 2 CPUs and 512 MB. The load tool, oha 1.17.0, used the other 2 CPUs. It kept 50 connections open and asked for `/` without a cookie for 15 seconds, after 4 seconds of warm-up. We did three rounds, each with a new container and a new copy of one SQLite file (10 users, 200 chirps; the page shows 50). Every answer had status 200. Both logs had no errors. The load tool asked for pages without compression.

The PHP container has Apache, PHP 8.4, OPcache on, and cached configuration, routes and views. For this test we updated all its packages (Laravel 12.78.0), which is newer than the version in the comparison above.

| Median of 3 rounds (lowest to highest) | Pages in a second | Middle wait | Slowest 1% wait at least | Highest memory |
|---|---|---|---|---|
| Laravel for PHP, as delivered | 75 (74 to 76) | 368 ms | 3,589 ms | 200 MB |
| Laravel for PHP, with the SQLite settings of the Rust framework | 91 (85 to 92) | 533 ms | 2,226 ms | 202 MB |
| Laravel for PHP, sessions in files | 95 (82 to 102) | 454 ms | 2,136 ms | 192 MB |
| **This port, Laravel for Rust 0.7.0** | **824 (778 to 895)** | **60 ms** | **103 ms** | **78 MB** |

With one connection, the middle time for a page was about 22 ms in PHP and 2.7 ms in this port.

**How to read this.**

- A fair statement is "about 9 to 11 times more pages in a second for this page". The factor is 11 against PHP as delivered, and 9 against the faster PHP settings.
- Rust uses the WAL mode of SQLite by default and PHP does not. This explains a part of the difference, thus the second row.
- These numbers must not be mixed with those of the first case study. That used a different computer.
- This test keeps the processors full. A site with few visitors sees the difference for one page, about 19 ms, and the network usually takes longer than that.
- Apache compresses pages and this port does not: 6 KB against 73 KB for the same page. Use a proxy or CDN that compresses, or add `CompressionLayer`. We did not include this work in the test.

### Compared with the axum port

Until 2026-12-30, [laravel--chirper-axum-rs](https://github.com/php2rust/laravel--chirper-axum-rs) used a different database driver (sqlx) and kept its sessions in memory, so a comparison with this port was not fair. It now uses the same driver as this framework (rusqlite 0.43.0), the same SQLite settings, the same memory allocator, and sessions in the database.

Measured on 2026-12-30, with the same method as above, but for 10 seconds in each round and on a different computer (4 virtual CPUs, Intel Xeon, 2.10 GHz). Do not mix these numbers with the table above.

| Median of 3 rounds (lowest to highest) | Pages in a second | Middle wait | Slowest 1% wait at least | Highest memory |
|---|---|---|---|---|
| Laravel for PHP, as delivered | 112 (108 to 121) | 203 ms | 3,019 ms | 197 MB |
| **This port, Laravel for Rust 0.7.0** | **1,274 (1,265 to 1,311)** | **39 ms** | **63 ms** | **80 MB** |
| **The axum port, without a framework like Laravel** | **2,289 (2,236 to 2,502)** | **21 ms** | **40 ms** | **90 MB** |

- For this page, the axum port answers about 1.8 times as many requests. An earlier series on the same day gave the same factor (its README has those numbers).
- With one connection, the middle time for a page was 1.6 ms in this port, 0.8 ms in the axum port and 15 ms in PHP.
- The memory of the two Rust ports is almost equal.
- The work is not identical. This port reads the authors with a second query, as Laravel does, and the axum port uses one join.
- The axum port has more code to write and maintain: about 880 lines of Rust against about 360 lines here, without tests, templates, comments and empty lines.

Each run is in `bench/axum-comparison.json`. The test is `bench/load.py` of the axum port.

### Images and scan

Scanned with Trivy 0.77.0, database of 2026-12-29:

| | Laravel for PHP | This port |
|---|---|---|
| Image, unpacked / compressed | 779 MB / 186 MB | 66 MB / 18 MB |
| Findings in the application packages | 0 after an update of all packages (84 before it) | 0 in 274 packages |
| Findings in the operating system | 2,084 (1,180 different numbers) | 0, there is no operating system in the image |

- **The 2,084 findings are from the Debian base image, not from PHP or Laravel.** 843 of them are for Linux kernel headers, which a container does not run. None had a corrected Debian version on that day. `php:8.4-fpm-alpine` alone had 12.
- With current packages, the application code is equal in this scan: 0 and 0. The scan does not show that Rust packages are safer than PHP packages.
- `cargo audit` also found nothing in `Cargo.lock` (371 packages, 1,698 advisories). But the framework is new, and few people have examined it yet. "No known problem" is not "no problem".
- Zero is true for one day only. The other port had 0 findings when it was made. On 2026-12-29 Trivy found 1 in it, and `cargo audit` found 6, because its packages were not updated. After an update on the same day, both tools found 0. Rust applications also need regular updates.

To repeat the test: build `Dockerfile` as `chirper:rust`. In an updated checkout of the original, build `bench/laravel.Dockerfile` as `chirper:php`, then the two targets of `bench/laravel-variants.Dockerfile` as `chirper:php-wal` and `chirper:php-file`. Make the data with `bench/seed.py` and run `bench/load.py`. `bench/load-results.json` also has runs of `chirper:handwritten`. That is an old version of `laravel--chirper-axum-rs`, with sqlx and sessions in memory; do not use it to compare the two ports.

## What we did not test

- MySQL and PostgreSQL. Only SQLite was used.
- Speed with MySQL or PostgreSQL, on a real network, with Laravel Octane, with PHP-FPM, or for other pages than `/`.
- Queues, mail, broadcasting, file storage. Chirper does not use them.
- Browsers other than Chromium.

The comparison tools expect the original in `../original` (port 8001) and this port on port 8002. Set `PARITY_ROOT` for a different folder. They delete the rows in both databases.

## Licence

MIT, see `LICENSE.md`. The views and assets come from `laravel/bootcamp`, whose `composer.json` states MIT. The Laravel and Chirper logos belong to Laravel. They are here only so that the two applications can be compared.
