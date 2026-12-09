# Builder MariaDB Alpine

FROM alpine:latest

RUN apk update \
 && apk upgrade \
 && apk add --no-cache mariadb mariadb-client mariadb-openrc vim \
 && mkdir -p /var/lib/mysql /run/mysqld \
 && chown -R mysql:mysql /var/lib/mysql /run/mysqld

COPY ./mariadb.conf /etc/my.cnf.d/mariadb-server.cnf
COPY ./docker-entrypoint.sh docker-entrypoint.sh
RUN chmod +x docker-entrypoint.sh \
 && mariadb-install-db --basedir=/usr --datadir=/var/lib/mysql --user=mysql --rpm \
 && chown -R mysql:mysql /var/lib/mysql

EXPOSE 3306

ENTRYPOINT ["sh", "docker-entrypoint.sh"]
