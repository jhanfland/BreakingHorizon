FROM node:22-alpine AS deps
WORKDIR /app
COPY package.json ./
# Use npm install (not ci) — no package-lock.json required for local dev
RUN npm install

FROM node:22-alpine AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .
RUN npm run build

FROM node:22-alpine AS runner
WORKDIR /app
ENV NODE_ENV=production
COPY --from=builder /app/.next/standalone ./
COPY --from=builder /app/.next/static ./.next/static
# public/ is optional — copy only if it exists
COPY --from=builder /app/public* ./public/
EXPOSE 3000
CMD ["node", "server.js"]
