#!/usr/bin/env sh

set -eu

mkdir -p /var/lib/mysql /run/mysqld
chown -R mysql:mysql /var/lib/mysql /run/mysqld

if [ ! -d "/var/lib/mysql/mysql" ]; then
  mariadb-install-db --basedir=/usr --datadir=/var/lib/mysql --user=mysql --rpm
  chown -R mysql:mysql /var/lib/mysql

  : "${MARIADB_DATABASE_NAME:?MARIADB_DATABASE_NAME is required}"
  : "${MARIADB_USER_NAME:?MARIADB_USER_NAME is required}"
  : "${MARIADB_USER_PASSWORD:?MARIADB_USER_PASSWORD is required}"

  ESCAPED_PASS=$(printf '%s' "$MARIADB_USER_PASSWORD" | sed "s/\\\\/\\\\\\\\/g; s/'/''/g")

  mariadbd --user=mysql --skip-grant-tables --bootstrap <<EOF
USE mysql;
FLUSH PRIVILEGES;
DELETE FROM mysql.user WHERE User='';
GRANT ALL PRIVILEGES ON *.* TO '$MARIADB_USER_NAME'@'%' IDENTIFIED VIA mysql_native_password USING PASSWORD('$ESCAPED_PASS') WITH GRANT OPTION;
GRANT ALL PRIVILEGES ON *.* TO '$MARIADB_USER_NAME'@'localhost' IDENTIFIED VIA mysql_native_password USING PASSWORD('$ESCAPED_PASS') WITH GRANT OPTION;
CREATE DATABASE IF NOT EXISTS \`$MARIADB_DATABASE_NAME\` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
FLUSH PRIVILEGES;
EOF
fi

exec mariadbd --user=mysql --console