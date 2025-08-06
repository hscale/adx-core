# ADX CORE API Reference

This document provides comprehensive API documentation for the ADX CORE platform. The platform follows RESTful API design principles with JSON request/response bodies.

## Table of Contents

1. [Overview](#overview)
2. [Authentication](#authentication)
3. [Common Patterns](#common-patterns)
4. [Error Handling](#error-handling)
5. [API Endpoints](#api-endpoints)
   - [Authentication Service](#authentication-service)
   - [Tenant Service](#tenant-service)
   - [Workflow Service](#workflow-service)
   - [File Service](#file-service)
   - [User Management](#user-management)
6. [Webhooks](#webhooks)
7. [Rate Limiting](#rate-limiting)
8. [SDKs and Libraries](#sdks-and-libraries)

## Overview

### Base URLs

| Environment | Base URL | Description |
|-------------|----------|-------------|
| Development | `http://localhost:8000` | Local development |
| Staging | `https://api-staging.adxcore.com` | Staging environment |
| Production | `https://api.adxcore.com` | Production environment |

### API Versioning

All API endpoints are versioned using URL path versioning:
- Current version: `v1`
- Example: `GET /api/v1/users`

### Content Types

- **Request Content-Type**: `application/json`
- **Response Content-Type**: `application/json`
- **File Uploads**: `multipart/form-data`

## Authentication

### Bearer Token Authentication

All API requests (except authentication endpoints) require a valid JWT token in the Authorization header:

```http
Authorization: Bearer <your-jwt-token>
```

### Getting an Authentication Token

```http
POST /api/v1/auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "your-password",
  "tenant_slug": "your-tenant"
}
```

**Response:**
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_in": 86400,
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "first_name": "John",
    "last_name": "Doe",
    "tenant_id": "550e8400-e29b-41d4-a716-446655440001"
  }
}
```

### Token Validation

```http
GET /api/v1/auth/validate
Authorization: Bearer <your-jwt-token>
```

**Response:**
```json
{
  "valid": true,
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "first_name": "John",
    "last_name": "Doe",
    "roles": ["user", "workflow_manager"]
  },
  "expires_at": "2024-01-01T12:00:00Z"
}
```

## Common Patterns

### Pagination

List endpoints support cursor-based pagination:

**Request:**
```http
GET /api/v1/users?limit=20&cursor=eyJpZCI6IjEyMyJ9
```

**Response:**
```json
{
  "data": [...],
  "pagination": {
    "limit": 20,
    "has_more": true,
    "next_cursor": "eyJpZCI6IjEyNCJ9",
    "total_count": 150
  }
}
```

### Filtering and Sorting

**Query Parameters:**
- `filter[field]=value` - Filter by field value
- `sort=field` - Sort by field (ascending)
- `sort=-field` - Sort by field (descending)
- `search=query` - Full-text search

**Example:**
```http
GET /api/v1/workflows?filter[status]=active&sort=-created_at&search=approval
```

### Field Selection

Use the `fields` parameter to specify which fields to include:

```http
GET /api/v1/users?fields=id,email,first_name
```

### Include Related Resources

Use the `include` parameter to include related resources:

```http
GET /api/v1/workflows?include=creator,executions
```

## Error Handling

### HTTP Status Codes

| Code | Meaning | Description |
|------|---------|-------------|
| 200 | OK | Request successful |
| 201 | Created | Resource created successfully |
| 204 | No Content | Request successful, no content returned |
| 400 | Bad Request | Invalid request syntax or parameters |
| 401 | Unauthorized | Authentication required or invalid |
| 403 | Forbidden | Access denied |
| 404 | Not Found | Resource not found |
| 409 | Conflict | Resource conflict (e.g., duplicate email) |
| 422 | Unprocessable Entity | Validation errors |
| 429 | Too Many Requests | Rate limit exceeded |
| 500 | Internal Server Error | Server error |

### Error Response Format

```json
{
  "error": {
    "code": "validation_failed",
    "message": "The request data is invalid",
    "details": {
      "field_errors": {
        "email": ["Email is required"],
        "password": ["Password must be at least 8 characters"]
      }
    },
    "request_id": "req_123456789"
  }
}
```

### Common Error Codes

| Code | Description |
|------|-------------|
| `unauthorized` | Invalid or missing authentication |
| `forbidden` | Insufficient permissions |
| `not_found` | Resource not found |
| `validation_failed` | Request validation errors |
| `rate_limit_exceeded` | Too many requests |
| `tenant_not_found` | Invalid tenant |
| `workflow_execution_failed` | Workflow execution error |

## API Endpoints

## Authentication Service

### User Registration

```http
POST /api/v1/auth/register
Content-Type: application/json

{
  "email": "newuser@example.com",
  "password": "securepassword123",
  "first_name": "Jane",
  "last_name": "Smith",
  "tenant_slug": "acme-corp"
}
```

**Response: 201 Created**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "newuser@example.com",
  "first_name": "Jane",
  "last_name": "Smith",
  "tenant_id": "550e8400-e29b-41d4-a716-446655440001",
  "is_verified": false,
  "created_at": "2024-01-01T12:00:00Z"
}
```

### User Login

```http
POST /api/v1/auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "password123",
  "tenant_slug": "acme-corp"
}
```

**Response: 200 OK**
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_in": 86400,
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "first_name": "John",
    "last_name": "Doe",
    "tenant_id": "550e8400-e29b-41d4-a716-446655440001"
  }
}
```

### User Logout

```http
POST /api/v1/auth/logout
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "message": "Logged out successfully"
}
```

### Password Reset Request

```http
POST /api/v1/auth/password/reset
Content-Type: application/json

{
  "email": "user@example.com",
  "tenant_slug": "acme-corp"
}
```

**Response: 200 OK**
```json
{
  "message": "Password reset email sent"
}
```

### Password Reset Confirm

```http
POST /api/v1/auth/password/reset/confirm
Content-Type: application/json

{
  "token": "reset-token-here",
  "new_password": "newsecurepassword123"
}
```

**Response: 200 OK**
```json
{
  "message": "Password reset successfully"
}
```

### Change Password

```http
PUT /api/v1/auth/password
Authorization: Bearer <token>
Content-Type: application/json

{
  "current_password": "oldpassword123",
  "new_password": "newpassword123"
}
```

**Response: 200 OK**
```json
{
  "message": "Password changed successfully"
}
```

## Tenant Service

### List Tenants

```http
GET /api/v1/tenants
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440001",
      "name": "Acme Corporation",
      "slug": "acme-corp",
      "domain": "acme.com",
      "is_active": true,
      "settings": {
        "features": ["workflows", "file_management"],
        "branding": {
          "logo_url": "https://cdn.example.com/logo.png",
          "primary_color": "#007acc"
        }
      },
      "created_at": "2024-01-01T12:00:00Z",
      "updated_at": "2024-01-01T12:00:00Z"
    }
  ],
  "pagination": {
    "limit": 20,
    "has_more": false,
    "total_count": 1
  }
}
```

### Get Tenant

```http
GET /api/v1/tenants/{tenant_id}
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440001",
  "name": "Acme Corporation",
  "slug": "acme-corp",
  "domain": "acme.com",
  "is_active": true,
  "settings": {
    "features": ["workflows", "file_management"],
    "branding": {
      "logo_url": "https://cdn.example.com/logo.png",
      "primary_color": "#007acc"
    }
  },
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T12:00:00Z"
}
```

### Create Tenant

```http
POST /api/v1/tenants
Authorization: Bearer <token>
Content-Type: application/json

{
  "name": "New Company",
  "slug": "new-company",
  "domain": "newcompany.com",
  "settings": {
    "features": ["workflows"]
  }
}
```

**Response: 201 Created**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440002",
  "name": "New Company",
  "slug": "new-company",
  "domain": "newcompany.com",
  "is_active": true,
  "settings": {
    "features": ["workflows"]
  },
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T12:00:00Z"
}
```

### Update Tenant

```http
PUT /api/v1/tenants/{tenant_id}
Authorization: Bearer <token>
Content-Type: application/json

{
  "name": "Updated Company Name",
  "settings": {
    "features": ["workflows", "file_management", "analytics"]
  }
}
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440001",
  "name": "Updated Company Name",
  "slug": "acme-corp",
  "domain": "acme.com",
  "is_active": true,
  "settings": {
    "features": ["workflows", "file_management", "analytics"]
  },
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T13:00:00Z"
}
```

## Workflow Service

### List Workflows

```http
GET /api/v1/workflows
Authorization: Bearer <token>
```

**Query Parameters:**
- `status` - Filter by status (draft, published, archived)
- `category` - Filter by category
- `created_by` - Filter by creator user ID

**Response: 200 OK**
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440010",
      "name": "Employee Onboarding",
      "description": "Standard onboarding process for new employees",
      "version": 2,
      "status": "published",
      "category": "hr",
      "definition": {
        "steps": [
          {
            "id": "step_1",
            "name": "Create User Account",
            "type": "task",
            "assignee": "hr_team"
          }
        ]
      },
      "metadata": {
        "tags": ["hr", "onboarding"],
        "estimated_duration": "2 hours"
      },
      "created_by": "550e8400-e29b-41d4-a716-446655440000",
      "created_at": "2024-01-01T12:00:00Z",
      "updated_at": "2024-01-01T12:00:00Z"
    }
  ],
  "pagination": {
    "limit": 20,
    "has_more": false,
    "total_count": 1
  }
}
```

### Get Workflow

```http
GET /api/v1/workflows/{workflow_id}
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440010",
  "name": "Employee Onboarding",
  "description": "Standard onboarding process for new employees",
  "version": 2,
  "status": "published",
  "category": "hr",
  "definition": {
    "steps": [
      {
        "id": "step_1",
        "name": "Create User Account",
        "type": "task",
        "assignee": "hr_team",
        "inputs": {
          "employee_name": {
            "type": "string",
            "required": true
          },
          "department": {
            "type": "string",
            "required": true
          }
        },
        "outputs": {
          "user_id": {
            "type": "string"
          }
        }
      }
    ],
    "flow": [
      {
        "from": "start",
        "to": "step_1"
      },
      {
        "from": "step_1",
        "to": "end"
      }
    ]
  },
  "metadata": {
    "tags": ["hr", "onboarding"],
    "estimated_duration": "2 hours"
  },
  "created_by": "550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T12:00:00Z"
}
```

### Create Workflow

```http
POST /api/v1/workflows
Authorization: Bearer <token>
Content-Type: application/json

{
  "name": "Document Approval",
  "description": "Process for approving important documents",
  "category": "approval",
  "definition": {
    "steps": [
      {
        "id": "review_step",
        "name": "Document Review",
        "type": "human_task",
        "assignee": "reviewer"
      }
    ]
  },
  "metadata": {
    "tags": ["approval", "documents"]
  }
}
```

**Response: 201 Created**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440011",
  "name": "Document Approval",
  "description": "Process for approving important documents",
  "version": 1,
  "status": "draft",
  "category": "approval",
  "definition": {
    "steps": [
      {
        "id": "review_step",
        "name": "Document Review",
        "type": "human_task",
        "assignee": "reviewer"
      }
    ]
  },
  "metadata": {
    "tags": ["approval", "documents"]
  },
  "created_by": "550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T12:00:00Z"
}
```

### Update Workflow

```http
PUT /api/v1/workflows/{workflow_id}
Authorization: Bearer <token>
Content-Type: application/json

{
  "name": "Updated Document Approval",
  "description": "Enhanced process for approving important documents",
  "definition": {
    "steps": [
      {
        "id": "review_step",
        "name": "Document Review",
        "type": "human_task",
        "assignee": "reviewer"
      },
      {
        "id": "approval_step",
        "name": "Final Approval",
        "type": "human_task",
        "assignee": "manager"
      }
    ]
  }
}
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440011",
  "name": "Updated Document Approval",
  "description": "Enhanced process for approving important documents",
  "version": 2,
  "status": "draft",
  "category": "approval",
  "definition": {
    "steps": [
      {
        "id": "review_step",
        "name": "Document Review",
        "type": "human_task",
        "assignee": "reviewer"
      },
      {
        "id": "approval_step",
        "name": "Final Approval",
        "type": "human_task",
        "assignee": "manager"
      }
    ]
  },
  "metadata": {
    "tags": ["approval", "documents"]
  },
  "created_by": "550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2024-01-01T12:00:00Z",
  "updated_at": "2024-01-01T13:00:00Z"
}
```

### Execute Workflow

```http
POST /api/v1/workflows/{workflow_id}/execute
Authorization: Bearer <token>
Content-Type: application/json

{
  "input": {
    "employee_name": "John Smith",
    "department": "Engineering"
  },
  "metadata": {
    "priority": "high",
    "due_date": "2024-01-05T17:00:00Z"
  }
}
```

**Response: 201 Created**
```json
{
  "execution_id": "550e8400-e29b-41d4-a716-446655440020",
  "workflow_id": "550e8400-e29b-41d4-a716-446655440010",
  "status": "running",
  "input": {
    "employee_name": "John Smith",
    "department": "Engineering"
  },
  "current_step": "step_1",
  "started_at": "2024-01-01T12:00:00Z",
  "temporal_workflow_id": "wf_abc123",
  "temporal_run_id": "run_def456"
}
```

### Get Workflow Execution

```http
GET /api/v1/workflows/executions/{execution_id}
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440020",
  "workflow_id": "550e8400-e29b-41d4-a716-446655440010",
  "status": "completed",
  "input": {
    "employee_name": "John Smith",
    "department": "Engineering"
  },
  "output": {
    "user_id": "550e8400-e29b-41d4-a716-446655440100",
    "onboarding_complete": true
  },
  "current_step": null,
  "steps_completed": [
    {
      "step_id": "step_1",
      "completed_at": "2024-01-01T14:00:00Z",
      "result": {
        "user_id": "550e8400-e29b-41d4-a716-446655440100"
      }
    }
  ],
  "started_at": "2024-01-01T12:00:00Z",
  "completed_at": "2024-01-01T14:00:00Z",
  "temporal_workflow_id": "wf_abc123",
  "temporal_run_id": "run_def456"
}
```

### List Workflow Executions

```http
GET /api/v1/workflows/executions
Authorization: Bearer <token>
```

**Query Parameters:**
- `workflow_id` - Filter by workflow
- `status` - Filter by status (running, completed, failed, cancelled)
- `started_after` - Filter by start date
- `started_before` - Filter by start date

**Response: 200 OK**
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440020",
      "workflow_id": "550e8400-e29b-41d4-a716-446655440010",
      "workflow_name": "Employee Onboarding",
      "status": "completed",
      "current_step": null,
      "started_at": "2024-01-01T12:00:00Z",
      "completed_at": "2024-01-01T14:00:00Z"
    }
  ],
  "pagination": {
    "limit": 20,
    "has_more": false,
    "total_count": 1
  }
}
```

## File Service

### Upload File

```http
POST /api/v1/files
Authorization: Bearer <token>
Content-Type: multipart/form-data

file: <binary data>
metadata: {
  "category": "documents",
  "tags": ["contract", "legal"]
}
```

**Response: 201 Created**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440030",
  "filename": "contract.pdf",
  "original_filename": "employment_contract.pdf",
  "mime_type": "application/pdf",
  "size_bytes": 2048576,
  "checksum": "sha256:abc123...",
  "storage_path": "files/2024/01/01/contract.pdf",
  "storage_provider": "minio",
  "metadata": {
    "category": "documents",
    "tags": ["contract", "legal"]
  },
  "uploaded_by": "550e8400-e29b-41d4-a716-446655440000",
  "uploaded_at": "2024-01-01T12:00:00Z",
  "download_url": "https://api.example.com/api/v1/files/550e8400-e29b-41d4-a716-446655440030/download"
}
```

### Get File Info

```http
GET /api/v1/files/{file_id}
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440030",
  "filename": "contract.pdf",
  "original_filename": "employment_contract.pdf",
  "mime_type": "application/pdf",
  "size_bytes": 2048576,
  "checksum": "sha256:abc123...",
  "metadata": {
    "category": "documents",
    "tags": ["contract", "legal"]
  },
  "uploaded_by": "550e8400-e29b-41d4-a716-446655440000",
  "uploaded_at": "2024-01-01T12:00:00Z",
  "download_url": "https://api.example.com/api/v1/files/550e8400-e29b-41d4-a716-446655440030/download"
}
```

### Download File

```http
GET /api/v1/files/{file_id}/download
Authorization: Bearer <token>
```

**Response: 200 OK**
```
Content-Type: application/pdf
Content-Disposition: attachment; filename="employment_contract.pdf"
Content-Length: 2048576

<binary file content>
```

### List Files

```http
GET /api/v1/files
Authorization: Bearer <token>
```

**Query Parameters:**
- `category` - Filter by category
- `mime_type` - Filter by MIME type
- `uploaded_after` - Filter by upload date
- `search` - Search in filename and metadata

**Response: 200 OK**
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440030",
      "filename": "contract.pdf",
      "original_filename": "employment_contract.pdf",
      "mime_type": "application/pdf",
      "size_bytes": 2048576,
      "metadata": {
        "category": "documents",
        "tags": ["contract", "legal"]
      },
      "uploaded_by": "550e8400-e29b-41d4-a716-446655440000",
      "uploaded_at": "2024-01-01T12:00:00Z"
    }
  ],
  "pagination": {
    "limit": 20,
    "has_more": false,
    "total_count": 1
  }
}
```

### Delete File

```http
DELETE /api/v1/files/{file_id}
Authorization: Bearer <token>
```

**Response: 204 No Content**

## User Management

### Get Current User Profile

```http
GET /api/v1/users/me
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "first_name": "John",
  "last_name": "Doe",
  "tenant_id": "550e8400-e29b-41d4-a716-446655440001",
  "is_active": true,
  "is_verified": true,
  "roles": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440040",
      "name": "user",
      "permissions": ["read:workflows", "execute:workflows"]
    }
  ],
  "last_login_at": "2024-01-01T11:00:00Z",
  "created_at": "2024-01-01T10:00:00Z",
  "updated_at": "2024-01-01T12:00:00Z"
}
```

### Update User Profile

```http
PUT /api/v1/users/me
Authorization: Bearer <token>
Content-Type: application/json

{
  "first_name": "John",
  "last_name": "Smith"
}
```

**Response: 200 OK**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "first_name": "John",
  "last_name": "Smith",
  "tenant_id": "550e8400-e29b-41d4-a716-446655440001",
  "is_active": true,
  "is_verified": true,
  "updated_at": "2024-01-01T13:00:00Z"
}
```

### List Users (Admin Only)

```http
GET /api/v1/users
Authorization: Bearer <token>
```

**Response: 200 OK**
```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "email": "user@example.com",
      "first_name": "John",
      "last_name": "Doe",
      "is_active": true,
      "is_verified": true,
      "last_login_at": "2024-01-01T11:00:00Z",
      "created_at": "2024-01-01T10:00:00Z"
    }
  ],
  "pagination": {
    "limit": 20,
    "has_more": false,
    "total_count": 1
  }
}
```

## Webhooks

### Webhook Events

The platform can send webhook notifications for various events:

| Event | Description |
|-------|-------------|
| `workflow.execution.started` | Workflow execution started |
| `workflow.execution.completed` | Workflow execution completed |
| `workflow.execution.failed` | Workflow execution failed |
| `user.created` | New user created |
| `file.uploaded` | File uploaded |

### Webhook Payload Format

```json
{
  "event": "workflow.execution.completed",
  "timestamp": "2024-01-01T12:00:00Z",
  "data": {
    "execution_id": "550e8400-e29b-41d4-a716-446655440020",
    "workflow_id": "550e8400-e29b-41d4-a716-446655440010",
    "status": "completed",
    "output": {
      "result": "success"
    }
  },
  "tenant_id": "550e8400-e29b-41d4-a716-446655440001"
}
```

### Webhook Security

Webhooks are signed using HMAC-SHA256. Verify the signature using the `X-ADX-Signature` header:

```python
import hmac
import hashlib

def verify_webhook(payload, signature, secret):
    expected = hmac.new(
        secret.encode('utf-8'),
        payload.encode('utf-8'),
        hashlib.sha256
    ).hexdigest()
    return hmac.compare_digest(f"sha256={expected}", signature)
```

## Rate Limiting

### Rate Limit Headers

All responses include rate limiting information:

```http
X-RateLimit-Limit: 1000
X-RateLimit-Remaining: 999
X-RateLimit-Reset: 1577836800
```

### Rate Limits by Endpoint

| Endpoint Category | Limit | Window |
|-------------------|-------|--------|
| Authentication | 10 requests | 1 minute |
| Workflow Execution | 100 requests | 1 hour |
| File Upload | 50 requests | 1 hour |
| General API | 1000 requests | 1 hour |

### Rate Limit Exceeded Response

```http
HTTP/1.1 429 Too Many Requests
X-RateLimit-Limit: 1000
X-RateLimit-Remaining: 0
X-RateLimit-Reset: 1577836800
Content-Type: application/json

{
  "error": {
    "code": "rate_limit_exceeded",
    "message": "Rate limit exceeded. Try again later.",
    "details": {
      "retry_after": 3600
    }
  }
}
```

## SDKs and Libraries

### Official SDKs

- **JavaScript/TypeScript**: `@adx-core/api-client`
- **Python**: `adx-core-python`
- **Rust**: `adx-core-rust-client`

### JavaScript Example

```javascript
import { ADXClient } from '@adx-core/api-client';

const client = new ADXClient({
  baseURL: 'https://api.adxcore.com',
  apiKey: 'your-api-key'
});

// Login
const { token } = await client.auth.login({
  email: 'user@example.com',
  password: 'password',
  tenantSlug: 'acme-corp'
});

// Execute workflow
const execution = await client.workflows.execute('workflow-id', {
  input: { name: 'John Doe' }
});

console.log('Execution ID:', execution.id);
```

### Python Example

```python
from adx_core import ADXClient

client = ADXClient(
    base_url='https://api.adxcore.com',
    api_key='your-api-key'
)

# Login
token_response = client.auth.login(
    email='user@example.com',
    password='password',
    tenant_slug='acme-corp'
)

# Execute workflow
execution = client.workflows.execute(
    workflow_id='workflow-id',
    input={'name': 'John Doe'}
)

print(f'Execution ID: {execution.id}')
```

### cURL Examples

#### Login
```bash
curl -X POST https://api.adxcore.com/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "password": "password",
    "tenant_slug": "acme-corp"
  }'
```

#### Execute Workflow
```bash
curl -X POST https://api.adxcore.com/api/v1/workflows/workflow-id/execute \
  -H "Authorization: Bearer your-jwt-token" \
  -H "Content-Type: application/json" \
  -d '{
    "input": {
      "name": "John Doe"
    }
  }'
```

#### Upload File
```bash
curl -X POST https://api.adxcore.com/api/v1/files \
  -H "Authorization: Bearer your-jwt-token" \
  -F "file=@document.pdf" \
  -F 'metadata={"category":"documents"}'
```

---

## Support and Resources

- **API Status**: https://status.adxcore.com
- **Documentation**: https://docs.adxcore.com
- **Support**: support@adxcore.com
- **GitHub**: https://github.com/adx-core

For more detailed examples and tutorials, visit our [developer documentation](https://docs.adxcore.com).