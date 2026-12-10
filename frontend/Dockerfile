# Build bản tĩnh rồi đóng vào image Caddy (thay caddy:2-alpine trong docker-compose.yml).
FROM node:22-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
# theme_key dự phòng khi backend chưa trả mùa hiện tại
ARG VITE_DEFAULT_THEME=default
ENV VITE_DEFAULT_THEME=$VITE_DEFAULT_THEME
RUN npm run build

FROM caddy:2-alpine
COPY --from=build /app/dist /srv
