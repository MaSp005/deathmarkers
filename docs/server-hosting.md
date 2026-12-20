# DeathMarkers Server Hosting for a GDPS

## Quick Setup

```sh
curl -sSfo docker-compose.yml https://raw.githubusercontent.com/MaSp005/deathmarkers/refs/heads/main/server/docker-compose.yml.template
docker compose up deathmarkers
```

## Reverse Proxies

The DeathMarkers server only cares about the paths `/list`, `/analysis` and `/submit` and sends a generic info message on the root path `/`. It's intended to be served from a reverse proxy, which you can additionally use to move it to a deeper parent path. For example, it's viable to proxy `//your.gdps.net/deathmarkers/` to the server. You don't need a special subdomain for DeathMarkers.

**Example partial Caddyfile:**

To send unused paths to your own configuration:

```caddyfile
your.gdps.net {
  handle /list {
    reverse_proxy deathmarkers:8048
  }
  handle /analysis {
    reverse_proxy deathmarkers:8048
  }
  handle /submit {
    reverse_proxy deathmarkers:8048
  }
  # ...
}
```

Or to nest DeathMarkers in its own sub-path:

```caddyfile
your.gdps.net {
  handle_path /deathmarkers {
    handle /list {
      reverse_proxy deathmarkers:8048
    }
    handle /analysis {
      reverse_proxy deathmarkers:8048
    }
    handle /submit {
      reverse_proxy deathmarkers:8048
    }
  }
  # ...
}
```

Remember to add the DeathMarkers server (ideally, only the `deathmarkers` service) to an external network that includes your central reverse proxy:

```yml
services:
  deathmarkers:
    # ...
    networks:
      - your_proxy_network
  # ...
networks:
  your_proxy_network:
    external: true
```

## Setting up the client

Players on your GDPS need to change DeathMarker's Server URL to one over which your server is reachable. In the above examples, that would be `https://your.gdps.net/` and `https://your.gdps.net/deathmarkers/`, respectively.

## Configuration

The server can be configured with environment variables:

| Variable | Behaviour | Default
| - | - | -
| `LISTEN_ADDRESS` | Sets the address the server listens to | `0.0.0.0:8048`
| `DATABASE_URL` | URL to connect to a postgres instance with | `postgres://postgres/deathmarkers`
| `MEMCACHED_URL` | Optional, URL to connect to memcached with | *unset*
| `EXCLUDE` | Comma separated list of level IDs for which to ignore submissions | *empty string*
| `ALLOWED_GDPS` | Discards actions not associated with this GDPS | `https://www.boomlings.com/database` (the official server)

Specifically `DATABASE_URL` can additionally be further populated with the variables `DATABASE_{USER,PASSWORD,HOST,NAME}` for values that cannot be expressed in a connection URL (e.g. if the password contains [reserved characters](https://www.rfc-editor.org/info/rfc3986/#section-2.2), and you don't want to percent-encode it)

You can also specify the command line argument `--no-salt` to disable salting useridents again in `/analysis`. This is primarily for reproducibility, and may save a little bit of performance for such calls, but is not recommended for production deployments.
