import { StdioServerTransport } from '@modelcontextprotocol/server/stdio';

import { Driver } from './actors.ts';
import { createDriverServer } from './server.ts';

// `npm --prefix e2e run driver`: the MCP driver over stdio for Claude Code (AC-Q2).
// BASE_URL (default http://127.0.0.1:8000) must be a loopback test-env build.

const driver = new Driver();
const server = createDriverServer(driver);
await server.connect(new StdioServerTransport());
const stop = () => void driver.shutdown().finally(() => process.exit(0));
process.on('SIGINT', stop);
process.on('SIGTERM', stop);
process.stdin.on('close', stop);
