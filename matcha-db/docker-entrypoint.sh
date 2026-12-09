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

  mariadbd --user=mysql --skip-grant-tables --bootstrap <<EOF
USE mysql;
FLUSH PRIVILEGES;
DELETE FROM mysql.user WHERE User = '';
CREATE USER IF NOT EXISTS '$MARIADB_USER_NAME'@'%' IDENTIFIED BY '$MARIADB_USER_PASSWORD';
ALTER USER '$MARIADB_USER_NAME'@'%' IDENTIFIED BY '$MARIADB_USER_PASSWORD';
GRANT ALL PRIVILEGES ON *.* TO '$MARIADB_USER_NAME'@'%' WITH GRANT OPTION;
CREATE DATABASE IF NOT EXISTS \`$MARIADB_DATABASE_NAME\` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
FLUSH PRIVILEGES;
EOF
fi

exec mariadbd --user=mysql --console
