# BrainSprout Setup Guide

BrainSprout does **not** spin up its own PostgreSQL container. Instead, point `DATABASE_URL` in `.env` at your existing PostgreSQL instance, and **the Rust backend automatically runs all database migrations and seeds default AI models on startup**.

---

## 1. Connecting to Your Existing Docker PostgreSQL

### Create the `brainsprout` Database
Run this against your existing Postgres container (replace `<pg-container>` and `<pg-user>` with yours):

```bash
docker exec -it <pg-container> psql -U <pg-user> -c "CREATE DATABASE brainsprout;"
```

### Configure `.env`
```bash
cp .env.example .env
```

Update `JWT_SECRET` and `APP_ENCRYPTION_KEY` in `.env` with long random strings for production, and choose the `DATABASE_URL` format matching how your existing Postgres container runs:

- **Option A — Postgres exposes port `5432` to the host:**
  - Running BrainSprout via Docker Compose:
    ```env
    DATABASE_URL=postgres://<pg-user>:<pg-password>@host.docker.internal:5432/brainsprout
    ```
  - Running BrainSprout locally (`cargo run`):
    ```env
    DATABASE_URL=postgres://<pg-user>:<pg-password>@localhost:5432/brainsprout
    ```

- **Option B — Postgres is only on a Docker network (no host port):**
  1. Check your Postgres container's network name:
     ```bash
     docker inspect -f '{{range $k,$v := .NetworkSettings.Networks}}{{$k}} {{end}}' <pg-container>
     ```
  2. Uncomment the `networks` sections in [docker-compose.yml](docker-compose.yml) and replace `my-postgres-network` with that network name.
  3. Set `DATABASE_URL` using your Postgres container/service name:
     ```env
     DATABASE_URL=postgres://<pg-user>:<pg-password>@<pg-container-name>:5432/brainsprout
     ```

### Initial Admin Account
Set these in `.env` before starting:
```env
ADMIN_USERNAME=admin
ADMIN_EMAIL=admin@brainsprout.local
ADMIN_PASSWORD=changeme123
ADMIN_DISPLAY_NAME=Admin
```
On startup, after running migrations, BrainSprout automatically creates this admin user if no admin exists yet. (If `ADMIN_USERNAME` / `ADMIN_PASSWORD` are left blank, the first user to register becomes admin.)

---

## 2. Running with Docker Compose

In [docker-compose.yml](docker-compose.yml), the frontend Nginx container is exposed on port `5175` and the backend API defaults to port `8080` (configurable via `PORT` in `.env`). Make sure `FRONTEND_ORIGIN` in `.env` includes `http://localhost:5175` (for example, `FRONTEND_ORIGIN=http://localhost:5173,http://localhost:5175`).

```bash
docker compose up -d --build
```
- **App**: http://localhost:5175
- **API Health**: http://localhost:8080/api/health (or `http://localhost:<PORT>/api/health` if `PORT` is customized in `.env`)

Log in with your admin credentials, open **Settings**, and configure:
1. Your **Gemini API Key** (encrypted at rest in Postgres with AES-256-GCM; alternatively set `GEMINI_API_KEY` in `.env` as a fallback)
2. Active **Text** and **Image** models (`gemini-2.5-flash`, `gemini-nano-banana-2.1`, or discover/add new ones anytime via **Model Manager**)
3. **Selective Level Images** (`Auto` with per-unit cap, or `Off`)
4. **Image Storage**: **Local Disk** (`./storage/images`, mounted to `/app/storage` in Docker) or **Cloudflare R2** (Account ID, Bucket Name, Access Key ID, Secret Access Key, optional Public Base URL)

---

## 3. Local Development (Without Docker for App)

### Backend (Rust)
```bash
cd backend
cargo run
```
Starts the Axum server on `http://localhost:8080` (or `PORT` from `.env`).

### Frontend (Vue 3 + Vite)
```bash
cd frontend
npm install
npm run dev
```
Vite runs on `http://localhost:5173` and proxies `/api/*` to `http://localhost:8080`.
