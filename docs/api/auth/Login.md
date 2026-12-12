## Login (Connexion)

### Endpoint

```
POST /api/v1/auth/login
```

### Payload

```json
{
  "emailAddress": "string",
  "password": "string"
}
```

### Réponse

**200 OK**

```json
{}
```

Note: HTTP-Only cookie with 6 minutes of alive time, used for confirmation.

**401 Unauthorized**

- Identifiants incorrects
- Utilisateur non trouvé

**403 Forbidden**

- Compte désactivé ou verrouillé
