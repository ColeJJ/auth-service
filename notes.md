# Ticket: Login/Logout

- nginx
    - Leitet Anfragen an die richtigen Services weiter.
    - Kann JWT-Tokens validieren (optional, z. B. via Lua oder OpenResty).
    - Blockiert nicht authentifizierte Anfragen zu geschützten Ressourcen.

```nginx configuration
# Verifiziere JWT, wenn vorhanden
auth_jwt "closed area";
auth_jwt_key_file /etc/nginx/jwt_public.pem;

location /login/ {
    proxy_pass http://localhost:8020/login;
}
```

- AuthService
    - "/login"
        1. req to UserService: checks input pw with user pw in
        2. valid -> creates and signs JWT Token
            - crate: jsonwebtoken
            - Content
                - userId
                - Role (Ticket: Autorisierung)
                - ExpireDate
        3. return JWT to API Gateway
    - "/logout"

- UserService
    - "/getAuthInfos"
        - returns userId for jwt
        - returns pw for comparison

🔄 Login Flow (Password Grant Type)

1. Mobile App sendet POST /login mit E-Mail + Passwort → NGINX → AuthService.
2. AuthService ruft UserService auf (GET /user?email=...) → erhält gehashtes Passwort.
3. Passwort wird mit dem eingegebenen via bcrypt/argon2/scrypt verglichen.
4. Bei Erfolg: AuthService erstellt ein JWT mit Claims (User-ID, Rollen etc.).
5. Antwort an App: { access_token, refresh_token }.

# Ticket: Service Security

🔒 Sicherheitsmaßnahmen

- Rate Limiting im NGINX für /login und /signup.
- Brute Force Protection im AuthService (Loginversuche pro IP/User).
- HTTPS Only: Auch lokal mit Self-Signed Zertifikaten testen.
- CSRF-Schutz (falls Refresh Token in Cookies gespeichert).

# Ticket: Autorisation

- JWT -> add Role
- Role will verify access to certain endpoints