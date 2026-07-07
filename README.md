# Dog Walking Bookings API

A simple API server to manage dog walking bookings.

## Installation

Make sure that Rust is installed, and then clone the repo:

```bash
git clone https://github.com/emirhan8180/dog-walking-bookings-api.git
cd dog-walking-bookings-api
MONGODB_URL={your_mongodb_url} cargo run # you can optionally provide SERVER_ADDR
```

## Usage

### Add a new owner

**Endpoint:** `POST /owner`

**Request:**

```json
{
  "name": "John"
}
```

**Response:**

```json
{
  "id": "123"
}
```

### Add a dog to an owner

**Endpoint:** `POST /dog`

**Request:**

```json
{
  "name": "Fido",
  "owner_id": "123"
}
```

**Response:**

```json
{
  "id": "123"
}
```

### Schedule a booking for an owner

**Endpoint:** `POST /bookings`

**Request:**

```json
{
  "owner_id": "123",
  "date": "1970-01-01T00:00:00.000+00:00"
}
```

**Response:**

```json
{
  "id": "123"
}
```

### List all upcoming bookings

**Endpoint:** `GET /bookings`

**Response:**

```json
[
  {
    "id": "123",
    "owner_id": "123",
    "date": "1970-01-01T00:00:00.000+00:00"
  }
]
```

### Cancel a booking

**Endpoint:** `DELETE /bookings/{id}`
