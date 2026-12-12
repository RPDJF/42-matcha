### Endpoint

```
POST /api/v1/auth/validate
```

### Payload

```json
{
    "otpCode": "string"
}
```
Note: Includes HTTP-only session_id cookie.

### Réponse

**201 Created**

```json
{
  "token": "string",
}
```
TODO: Send the rest of the user:
```json
"data": {
  "uuid": "string",
  "emailAddress": "string",
  "firstName": "string",
  "lastName": "string",
  "lastAlive": "number",
  "age": "number",
  "avatar": "string",
  "status": "single" | "couple" | "free",
  "gender": "frontend" | "backend" | "fullstack",
  "interestedIn": [ "frontend" | "backend" | "fullstack" ],
  "city": "string",
  "rating": "number",
  "pictures": [
    {
      "id": "string",
      "url": "string"
    }
  ],
  "interests": ["string"],
  "biography": "string",
  "role": "user" | "administrator",
  "location": {
    "lat": "number",
    "lng": "number"
  }
}
```

**400 Bad Request**
- otpCode is not a 6-digit string

**404 Not Found**
- session_id does not exist

**422 Unprocessable Entity**
- otpCode doesn't match session_id
