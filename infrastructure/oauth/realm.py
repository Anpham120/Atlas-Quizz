#!/usr/bin/env python3
"""Generate a Keycloak import for a pre-registered Atlas Connect client."""

import argparse
import json
import os
from pathlib import Path
from urllib.parse import urlsplit


SCOPES = ("drafts:read", "drafts:write", "drafts:submit")


def realm(resource, client_id, redirect_uri, secret):
    return {
        "realm": "atlas-connect",
        "enabled": True,
        "sslRequired": "all",
        "registrationAllowed": False,
        "bruteForceProtected": True,
        "accessTokenLifespan": 300,
        "revokeRefreshToken": True,
        "clientScopes": [{"name": scope, "protocol": "openid-connect", "attributes": {
            "include.in.token.scope": "true",
        }} for scope in SCOPES],
        "clients": [
            {
                "clientId": resource,
                "enabled": True,
                "protocol": "openid-connect",
                "publicClient": False,
                "clientAuthenticatorType": "client-secret",
                "secret": secret,
                "standardFlowEnabled": False,
                "directAccessGrantsEnabled": False,
                "serviceAccountsEnabled": False,
                "attributes": {"resource_url": resource},
            },
            {
                "clientId": client_id,
                "enabled": True,
                "protocol": "openid-connect",
                "publicClient": True,
                "standardFlowEnabled": True,
                "directAccessGrantsEnabled": False,
                "implicitFlowEnabled": False,
                "serviceAccountsEnabled": False,
                "redirectUris": [redirect_uri],
                "attributes": {"pkce.code.challenge.method": "S256"},
                "defaultClientScopes": ["drafts:read"],
                "optionalClientScopes": ["drafts:write", "drafts:submit"],
                "protocolMappers": [{
                    "name": "Subject",
                    "protocol": "openid-connect",
                    "protocolMapper": "oidc-sub-mapper",
                    "config": {"access.token.claim": "true", "introspection.token.claim": "true"},
                }, {
                    "name": "Atlas Connect resource",
                    "protocol": "openid-connect",
                    "protocolMapper": "oidc-audience-mapper",
                    "config": {
                        "included.client.audience": resource,
                        "access.token.claim": "true",
                        "introspection.token.claim": "true",
                    },
                }],
            },
        ],
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--resource", required=True)
    parser.add_argument("--client-id", required=True)
    parser.add_argument("--redirect-uri", required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    resource = urlsplit(args.resource)
    redirect = urlsplit(args.redirect_uri)
    if (resource.scheme != "https" or not resource.hostname or resource.path != "/mcp"
            or resource.query or resource.fragment or resource.username):
        parser.error("The resource must be the HTTPS /mcp URL.")
    if (redirect.scheme != "https" and not (redirect.scheme == "http" and redirect.hostname == "127.0.0.1")):
        parser.error("The redirect must use HTTPS or IPv4 loopback HTTP.")
    if "*" in args.redirect_uri or not redirect.hostname or redirect.username or redirect.fragment:
        parser.error("Register the exact client redirect URI.")
    secret = os.environ["ATLAS_MCP_INTROSPECTION_SECRET"]
    if len(secret) < 32:
        parser.error("Use a generated introspection secret with at least 32 characters.")
    fd = os.open(args.output, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w", encoding="utf-8") as output:
        json.dump(realm(args.resource, args.client_id, args.redirect_uri, secret), output, indent=2)
        output.write("\n")


if __name__ == "__main__":
    main()
