# Dashboard Micro-Frontend

This is the dashboard micro-frontend for ADX CORE, running on port 3006.

## Development

```bash
# Install dependencies
npm install

# Start development server
npm run dev

# Build for production
npm run build

# Run tests
npm run test
```

## Architecture

This micro-frontend is part of the ADX CORE frontend microservices architecture:

- **Framework**: react
- **Port**: 3006
- **BFF Service**: Port 4006
- **Module Federation**: Exposes `./App` and `./routes`

## Integration

This micro-frontend integrates with:
- Shell application (port 3000)
- Dashboard BFF service (port 4006)
- Shared design system
- Global event bus

## Features

- [ ] Add your features here
- [ ] Feature 1
- [ ] Feature 2

## API Integration

The micro-frontend communicates with its BFF service at:
- Development: http://localhost:4006
- Production: /api

## Testing

```bash
# Unit tests
npm run test

# UI tests
npm run test:ui

# Type checking
npm run type-check
```
