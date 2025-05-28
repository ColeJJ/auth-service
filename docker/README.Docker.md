### Build the image

First build the image:

```
docker build --tag auth-service:v{version} ./../.

e.g.
docker build --tag auth-service:v0.8.0 ./../
```

Then check it via: `docker images`

### Building and running this application

You can run this microservice with the compose file in /local_deploy

```
cd local_deploy
docker compose up -d
```

This service will be available at http://localhost:8000.