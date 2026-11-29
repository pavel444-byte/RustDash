# Deploy RustDash with persistent storage

## Railway Free

Railway's Free plan includes a 500 MB persistent volume and $1 in usage credit per month. CPU, RAM, storage, and outbound traffic share that credit. The service sleeps when idle and may pause until the next billing cycle if the credit runs out. Railway keeps volume files when that happens. No credit card is required for the Free plan. [Free plan](https://docs.railway.com/pricing/free-plan) · [Volume limits](https://docs.railway.com/volumes/reference)

1. In Railway, create a project with **Deploy from GitHub repo** and select `pavel444-byte/RustDash` on `main`. Railway uses the Dockerfile at the root of the repository.
2. Attach a **Volume** to the RustDash service and set its mount path to `/data`. Keep that same volume attached for every redeploy. The Free plan supports one volume per project and one replica for this service.
3. Set these service variables and deploy.

   ```dotenv
   GDPS_REQUIRE_MOUNT=1
   PORT=8080
   RAILWAY_RUN_UID=0
   ```

   Railway starts the entrypoint as root to initialize permissions on the volume. The entrypoint then runs RustDash as UID 10001. RustDash refuses to start if `/data` is missing its mount. [Railway volume permissions](https://docs.railway.com/volumes#permissions)

4. In **Settings → Networking**, generate a public domain with target port **8080**. In **Deploy**, set **Healthcheck Path** to `/healthz`. RustDash uses the generated Railway hostname when it reports the cloud-save endpoint. If you add a custom domain, set `GDPS_PUBLIC_URL=https://your-domain.example/database`.
5. Open `https://YOUR-DOMAIN/healthz` and check for `ok`. Add `https://YOUR-DOMAIN/database` in the Geode mod. Upload a test level and redeploy the service with the same volume to confirm that the level remains available.

New Railway accounts may start in a trial. Select the Free plan when the trial ends and redeploy as instructed by Railway. Avoid keep-alive polling on the Free plan. It can increase resource usage by keeping the service awake. Create a volume backup in the Railway dashboard and keep a copy outside the project before deletion or migration. [Free plan and trial transitions](https://docs.railway.com/pricing/free-plan) · [Volume backups](https://docs.railway.com/volumes/backups)

### Larger free storage

Oracle Cloud Always Free offers eligible compute instances and up to 200 GB of free block storage across boot and block volumes. It requires managing a VM, and account signup and regional capacity can affect availability. Oracle can reclaim idle Always Free compute. On a provisioned VM, install Docker and Compose and use the [repository's Docker instructions](../README.md#run-with-docker), with an HTTPS reverse proxy and the volume on persistent disk. [Oracle Always Free resources](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm)

## Dokploy

1. Create a **Docker Compose** service and select the GitHub repo `pavel444-byte/RustDash`, branch `main`, and Compose Path `./compose.yaml`.
2. Add `GDPS_PUBLIC_URL=https://gdps.your-domain.example/database` to the service environment. The Compose file also publishes a loopback port. If port 8080 is occupied, set `GDPS_PORT=18080` or select another free host port.
3. Under **Domains**, add your GDPS hostname, select the `gdps` Compose service, and set **Container Port** to **8080**. Enable HTTPS. Add DNS for the host and deploy.
4. Check `https://gdps.your-domain.example/healthz`, then use the same hostname with `/database` in Geode. Keep the project and its named `gdps-data` volume when redeploying. The volume is independent of Dokploy's Git checkout. [Dokploy Compose](https://docs.dokploy.com/docs/core/docker-compose) · [Dokploy domains](https://docs.dokploy.com/docs/core/domains)

### Back up a Docker Compose volume

From the Compose project directory, stop all services that write to the volume. Save the archive somewhere outside the deployment's checkout. Use the same Compose project name and file options for all commands.

```sh
docker compose stop
docker compose run --rm --no-deps -T --entrypoint tar gdps -C /data -czf - . > rustdash-backup.tar.gz
tar -tzf rustdash-backup.tar.gz
docker compose up -d --wait
```
