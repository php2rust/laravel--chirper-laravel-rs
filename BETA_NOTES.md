# Laravel for Rust 0.7.0: what we found when we ported a PHP application

Checked on 2026-12-29 with one small application, on SQLite. The framework is a beta and changes quickly, so check each point again before you use it.

## Before you plan a migration

1. **There is no conversion path in the documentation.** We searched the 0.7.0 guides for "PHP" and "Blade" and found neither word. We wrote each handler, model and migration by hand.
2. **The framework moves fast.** crates.io shows 13 releases between 29 November and 27 December 2026, from 0.1.0 to 0.7.0. The upgrade guide has a section for each version from 0.2.0. Fix the exact version and plan time for upgrades.
3. **The guides on the main branch can be ahead of the release.** We followed the sign-in guide there and the code did not compile, because `InvalidCredentials` is not in 0.7.0. Read the guide at the tag of your version, or the copy in the crate.
4. **Blade views need conversion.** The framework uses Jinja templates. A script of about 50 lines was enough for the 6 views of Chirper. Views with PHP code in them, custom directives or component classes need manual work. The default front end for new applications is Inertia with React.

## Problems that can hurt a live site

1. **On SQLite, the two frameworks write dates differently.** PHP writes `2026-12-29 06:27:00`. Rust writes `2026-12-29T06:27:00+00:00`. SQLite compares these as text. If both applications write on the same day, "latest first" can be wrong in both. We made this occur with two rows (`parity/order.py`). A one-time change from PHP to Rust is safe for this sort order, because later rows still sort later. We did not test MySQL or PostgreSQL, which have real date types.
2. **People with a password of more than 72 bytes can lose access.** PHP accepts such a password and bcrypt ignores the end. The documented `Password` field refuses it before the check. This port reads the sign-in password as text and converts it, and a test covers this.
3. **Empty dates cause an error page.** `timestamps()` permits null, but the default `User` model does not. One user row without `created_at` made the whole feed answer 500. PHP showed the page. Look for null values in old data, and use `Option<Timestamp>`.
4. **Everyone must sign in again.** The session and "remember me" cookies of PHP are not accepted.
5. **The `sessions` and `cache` tables are not the same.** The columns `last_activity` and `expiration` are integers in PHP and dates in Rust. SQLite accepted both. A stricter database can refuse them, so make new tables for Rust.
6. **Migrations with the same file name do not run again.** This is good for `users`. But it also means that the `sessions` and `cache` tables keep their PHP format.
7. **Do not add the documented lower-case step for email without a check.** The guide shows `#[transform(lowercase)]`. On SQLite and PostgreSQL, a person stored as `Mixed@Example.com` would then not be found. We concluded this from the guide and did not test it.
8. **There is no migration rollback.** The guide says that migrations only go forward.
9. **Pages are not compressed by default.** Apache sent the first page as 6 KB, the Rust application as 73 KB. Use a proxy or CDN that compresses, or add `CompressionLayer`, which the middleware guide describes.

## Better than the original without extra work

- A sign-in limit, and two security headers on each response.
- A form with a list in place of a text gives a message. The PHP original answers 500 on the next page.
- The compiler refuses an input type that does not say who can send it.
- Wrong template names and variables are still found only when the page runs, as in PHP. Test each page.
