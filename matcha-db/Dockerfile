# MariaDB Alpine

FROM alpine:latest

RUN apk update
RUN apk upgrade
RUN apk add mariadb mariadb-client mariadb-openrc vim
RUN mkdir -p /var/lib/mysql
RUN mkdir -p /run/mysqld
RUN chown -R mysql:mysql /var/lib/mysql
RUN chown -R mysql:mysql /run/mysqld
COPY conf/mariadb.conf /etc/my.cnf.d/mariadb-server.cnf
COPY tools/bootstrap.sh /tmp/bootstrap.sh
RUN mariadb-install-db --basedir=/usr --datadir=/var/lib/mysql --user=mysql --rpm

EXPOSE 3306

ENTRYPOINT ["sh", "/tmp/bootstrap.sh"]
