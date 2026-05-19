# syntax=docker/dockerfile:1.7

FROM node:20-bookworm-slim AS builder
WORKDIR /build
RUN corepack enable

COPY package.json pnpm-lock.yaml* pnpm-workspace.yaml ./
COPY apps/dashboard/package.json ./apps/dashboard/

RUN pnpm install --frozen-lockfile || pnpm install

COPY apps/dashboard ./apps/dashboard
RUN pnpm --filter dashboard build

FROM node:20-bookworm-slim
WORKDIR /app
RUN useradd -m -u 10002 helm

COPY --from=builder /build/apps/dashboard/build ./build
COPY --from=builder /build/apps/dashboard/package.json ./
COPY --from=builder /build/apps/dashboard/node_modules ./node_modules

USER helm
EXPOSE 3000
ENV NODE_ENV=production HOST=0.0.0.0 PORT=3000
CMD ["node", "build/index.js"]
