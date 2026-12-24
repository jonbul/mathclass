# ---- build ----
FROM node:22-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --ignore-scripts --no-audit --no-fund
COPY . .
# Emergency service worker kill switch: docker build --build-arg MC_SW_KILL=1 (README "Service worker")
ARG MC_SW_KILL=0
RUN MC_SW_KILL=$MC_SW_KILL npm run build

# ---- runtime ----
FROM nginx:alpine
# Changes every week in ops/deploy.sh, so the security fixes below are never an old cached layer.
ARG SECURITY_WEEK=none
RUN echo "security updates: $SECURITY_WEEK" && apk upgrade --no-cache
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY security-headers.conf /etc/nginx/snippets/security-headers.conf
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 443
