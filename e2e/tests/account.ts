// The CI job creates this local account with `user:create` and a random
// password in E2E_PASSWORD (issue #8); by hand, create one the same way.
export const email = process.env.E2E_EMAIL ?? 'e2e@example.test';
export const password = process.env.E2E_PASSWORD ?? '';
