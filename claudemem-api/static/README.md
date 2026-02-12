# ClaudeMem Web UI

A responsive web interface for viewing and managing ClaudeMem data.

## Features

- **Session Management**: View all sessions with status and observation counts
- **Timeline View**: Visualize conversation history with color-coded events
- **Search Interface**: Full-text search across all memories
- **Real-time Updates**: SSE-powered live updates for new observations and sessions
- **Statistics Dashboard**: Overview of total sessions, observations, and system status
- **Responsive Design**: Works on desktop, tablet, and mobile devices

## Getting Started

### 1. Start the API Server

```bash
cargo run --bin claudemem-server
```

The server will start at `http://localhost:3000`

### 2. Access the Web UI

Open your browser and navigate to:
```
http://localhost:3000/static/index.html
```

## User Interface

### Sessions Tab

- View all sessions sorted by creation date
- Click any session card to view its timeline
- Use "Refresh" to reload the session list
- Use "New Session" to create a new session

### Timeline View

- Visual timeline of all observations in a session
- Color-coded by type:
  - 🟢 Green: User messages
  - 🔵 Blue: Assistant messages
  - 🟠 Orange: Tool use
- Shows timestamp and content preview

### Search Tab

- Full-text search across all memories
- Results show relevance score
- Click results to view context

### Statistics Tab

- Total sessions count
- Total observations count
- Daemon status
- API version

## Real-time Updates

The UI automatically updates when:

- A new session is created
- A new observation is added to the current session
- A session is ended

Connection status indicator shows:
- 🟢 Connected: SSE stream active
- 🔴 Disconnected: Attempting to reconnect

## API Endpoints Used

| Endpoint | Method | Purpose |
|----------|--------|---------|
| `/api/sessions` | GET | List all sessions |
| `/api/sessions` | POST | Create new session |
| `/api/sessions/:id` | GET | Get session details |
| `/api/timeline/:session_id` | GET | Get session timeline |
| `/api/search` | POST | Search memories |
| `/api/events` | GET | SSE event stream |
| `/metrics` | GET | System statistics |
| `/health` | GET | Health check |

## Technical Stack

- **Frontend**: Vanilla JavaScript (no frameworks)
- **Styling**: Pure CSS with responsive design
- **Backend**: Rust + Axum
- **Real-time**: Server-Sent Events (SSE)
- **Build**: No build step required

## Browser Support

- Chrome/Edge 88+
- Firefox 78+
- Safari 14+
- Mobile browsers (iOS Safari, Chrome Android)

## Development

### File Structure

```
claudemem-api/static/
├── index.html      # Main HTML structure
├── style.css       # Responsive styling
└── app.js          # Application logic + SSE
```

### Customization

**Colors**: Edit CSS variables in `style.css`:

```css
/* Main gradient */
background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);

/* Primary color */
background: #667eea;

/* Success color */
background: #4caf50;
```

**API Base URL**: Modify in `app.js`:

```javascript
const API_BASE = window.location.origin;  // Default: same origin
```

## Testing

### Manual Test Checklist

- [ ] Load sessions list successfully
- [ ] Create new session
- [ ] View session timeline
- [ ] Search memories
- [ ] Check statistics
- [ ] Verify SSE connection (green indicator)
- [ ] Test real-time updates (create observation, see it appear)
- [ ] Test responsive design (resize browser)

### Automated Tests

Run the API test suite:

```bash
cargo test --package claudemem-api
```

## Troubleshooting

### UI Not Loading

1. Check that API server is running: `curl http://localhost:3000/health`
2. Verify static files exist: `ls claudemem-api/static/`
3. Check browser console for errors

### SSE Not Connecting

1. Verify `/api/events` endpoint: `curl http://localhost:3000/api/events`
2. Check CORS settings in `routes.rs`
3. Verify firewall allows persistent connections

### Sessions Not Loading

1. Check database file exists: `ls -la ./claudemem.cmem`
2. Verify API logs for errors
3. Try creating a new session to test write access

## Future Enhancements

- [ ] Export session data as JSON/markdown
- [ ] Delete session functionality
- [ ] Edit session metadata
- [ ] Advanced search filters (date range, type, session)
- [ ] Pagination for large datasets
- [ ] Keyboard shortcuts
- [ ] Dark mode
- [ ] Offline support with service workers

## License

MIT License - See LICENSE file for details
