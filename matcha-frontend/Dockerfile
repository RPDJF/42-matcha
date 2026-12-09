# Builder Frontend

FROM node:24-alpine

WORKDIR /app/frontend

COPY package.json package-lock.json ./
RUN npm ci

COPY angular.json tsconfig.json tsconfig.app.json ./
COPY tailwind.config.js ./
COPY .postcssrc.json ./
COPY environments ./environments

COPY src ./src

COPY --chmod=755 docker-entrypoint.sh ./docker-entrypoint.sh

EXPOSE 4200

ENTRYPOINT ["./docker-entrypoint.sh"]
