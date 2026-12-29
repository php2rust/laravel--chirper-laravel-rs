# Two variants of the image from laravel.Dockerfile, to separate the settings from the language.
ARG BASE=chirper:php
FROM ${BASE} AS sqlite-wal
# The SQLite settings that Laravel for Rust uses by default. Laravel for PHP leaves them unset.
RUN sed -i "s/'busy_timeout' => null/'busy_timeout' => 5000/; s/'journal_mode' => null/'journal_mode' => 'wal'/; s/'synchronous' => null/'synchronous' => 'normal'/" config/database.php \
 && php artisan config:cache && chown -R www-data:www-data storage bootstrap/cache database

FROM ${BASE} AS file-sessions
ENV SESSION_DRIVER=file
RUN php artisan config:cache && chown -R www-data:www-data storage bootstrap/cache database
