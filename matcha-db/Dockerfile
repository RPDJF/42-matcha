# Builder MariaDB Alpine

FROM alpine:latest

RUN apk add --no-cache mariadb mariadb-client \
 && mkdir -p /var/lib/mysql /run/mysqld \
 && chown -R mysql:mysql /var/lib/mysql /run/mysqld

COPY ./mariadb.conf /etc/my.cnf.d/mariadb-server.cnf
COPY ./docker-entrypoint.sh /docker-entrypoint.sh
RUN chmod +x /docker-entrypoint.sh

EXPOSE 3306

ENTRYPOINT ["/docker-entrypoint.sh"]