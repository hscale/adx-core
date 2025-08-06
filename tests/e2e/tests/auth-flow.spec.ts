import { test, expect } from '@playwright/test';

test.describe('Authentication Flow', () => {
  const testUser = {
    email: 'e2e.test@example.com',
    password: 'TestPassword123!',
    firstName: 'E2E',
    lastName: 'Test'
  };

  test.beforeEach(async ({ page }) => {
    // Navigate to the application
    await page.goto('/');
  });

  test('should display login page when not authenticated', async ({ page }) => {
    // Should redirect to login page or show login form
    await expect(page).toHaveURL(/.*\/(login|auth)/);
    await expect(page.locator('h1, h2')).toContainText(/sign in|login/i);

    // Check for login form elements
    await expect(page.locator('input[type="email"], input[name="email"]')).toBeVisible();
    await expect(page.locator('input[type="password"], input[name="password"]')).toBeVisible();
    await expect(page.locator('button[type="submit"], button:has-text("sign in"), button:has-text("login")')).toBeVisible();
  });

  test('should show validation errors for invalid login attempts', async ({ page }) => {
    await page.goto('/login');

    // Try to submit empty form
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    // Should show validation errors
    await expect(page.locator('text=/email.*required/i, text=/please.*email/i')).toBeVisible({ timeout: 5000 });

    // Try with invalid email format
    await page.fill('input[type="email"], input[name="email"]', 'invalid-email');
    await page.fill('input[type="password"], input[name="password"]', 'password');
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    // Should show email format error
    await expect(page.locator('text=/valid.*email/i, text=/email.*format/i')).toBeVisible({ timeout: 5000 });
  });

  test('should show error for invalid credentials', async ({ page }) => {
    await page.goto('/login');

    // Fill in invalid credentials
    await page.fill('input[type="email"], input[name="email"]', 'nonexistent@example.com');
    await page.fill('input[type="password"], input[name="password"]', 'wrongpassword');
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    // Should show error message
    await expect(page.locator('text=/invalid.*credentials/i, text=/email.*password.*incorrect/i, [role="alert"]')).toBeVisible({ timeout: 10000 });
  });

  test('should successfully register a new user', async ({ page }) => {
    await page.goto('/register');

    // Fill registration form
    await page.fill('input[name="firstName"], input[name="first_name"]', testUser.firstName);
    await page.fill('input[name="lastName"], input[name="last_name"]', testUser.lastName);
    await page.fill('input[type="email"], input[name="email"]', testUser.email);
    await page.fill('input[type="password"], input[name="password"]', testUser.password);

    // Handle confirm password field if it exists
    const confirmPasswordField = page.locator('input[name="confirmPassword"], input[name="confirm_password"]');
    if (await confirmPasswordField.isVisible()) {
      await confirmPasswordField.fill(testUser.password);
    }

    // Submit registration
    await page.click('button[type="submit"], button:has-text("register"), button:has-text("sign up")');

    // Should redirect to success page or dashboard
    await expect(page).toHaveURL(/.*\/(dashboard|home|welcome|success)/, { timeout: 15000 });

    // Should show success message or user info
    await expect(page.locator(`text=/${testUser.firstName}/i, text=/welcome/i`)).toBeVisible({ timeout: 5000 });
  });

  test('should successfully login with valid credentials', async ({ page }) => {
    await page.goto('/login');

    // Fill login form
    await page.fill('input[type="email"], input[name="email"]', testUser.email);
    await page.fill('input[type="password"], input[name="password"]', testUser.password);
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    // Should redirect to dashboard or main application
    await expect(page).toHaveURL(/.*\/(dashboard|home|app)/, { timeout: 15000 });

    // Should show user info or welcome message
    await expect(page.locator(`text=/${testUser.firstName}/i, [data-testid="user-menu"], nav`)).toBeVisible({ timeout: 5000 });
  });

  test('should maintain authentication state across page reloads', async ({ page }) => {
    // Login first
    await page.goto('/login');
    await page.fill('input[type="email"], input[name="email"]', testUser.email);
    await page.fill('input[type="password"], input[name="password"]', testUser.password);
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    // Wait for redirect
    await expect(page).toHaveURL(/.*\/(dashboard|home|app)/, { timeout: 15000 });

    // Reload the page
    await page.reload();

    // Should still be authenticated and not redirect to login
    await expect(page).not.toHaveURL(/.*\/(login|auth)/);
    await expect(page.locator(`text=/${testUser.firstName}/i, [data-testid="user-menu"]`)).toBeVisible({ timeout: 5000 });
  });

  test('should successfully logout user', async ({ page }) => {
    // Login first
    await page.goto('/login');
    await page.fill('input[type="email"], input[name="email"]', testUser.email);
    await page.fill('input[type="password"], input[name="password"]', testUser.password);
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    // Wait for redirect
    await expect(page).toHaveURL(/.*\/(dashboard|home|app)/, { timeout: 15000 });

    // Find and click logout button (might be in a dropdown menu)
    const userMenu = page.locator('[data-testid="user-menu"], .user-menu, .profile-menu');
    if (await userMenu.isVisible()) {
      await userMenu.click();
    }

    const logoutButton = page.locator('button:has-text("logout"), button:has-text("sign out"), a:has-text("logout"), a:has-text("sign out")');
    await logoutButton.click();

    // Should redirect to login page
    await expect(page).toHaveURL(/.*\/(login|auth|home)/, { timeout: 10000 });

    // Should show login form again
    await expect(page.locator('input[type="email"], input[name="email"]')).toBeVisible();
  });

  test('should redirect unauthorized users to login', async ({ page }) => {
    // Try to access protected route directly
    await page.goto('/dashboard');

    // Should redirect to login
    await expect(page).toHaveURL(/.*\/(login|auth)/, { timeout: 10000 });

    // Try another protected route
    await page.goto('/profile');
    await expect(page).toHaveURL(/.*\/(login|auth)/, { timeout: 10000 });
  });

  test('should handle password reset flow', async ({ page }) => {
    await page.goto('/login');

    // Click forgot password link
    await page.click('a:has-text("forgot password"), a:has-text("reset password"), button:has-text("forgot password")');

    // Should navigate to password reset page
    await expect(page).toHaveURL(/.*\/(forgot|reset|password)/, { timeout: 5000 });

    // Fill email and submit
    await page.fill('input[type="email"], input[name="email"]', testUser.email);
    await page.click('button[type="submit"], button:has-text("reset"), button:has-text("send")');

    // Should show success message
    await expect(page.locator('text=/email.*sent/i, text=/check.*email/i, [role="alert"]')).toBeVisible({ timeout: 10000 });
  });

  test('should validate password strength during registration', async ({ page }) => {
    await page.goto('/register');

    // Fill other fields first
    await page.fill('input[name="firstName"], input[name="first_name"]', testUser.firstName);
    await page.fill('input[name="lastName"], input[name="last_name"]', testUser.lastName);
    await page.fill('input[type="email"], input[name="email"]', 'new.user@example.com');

    // Try weak password
    await page.fill('input[type="password"], input[name="password"]', '123');

    // Should show password strength indicator or validation message
    await expect(page.locator('text=/password.*weak/i, text=/password.*strong/i, .password-strength')).toBeVisible({ timeout: 3000 });

    // Try strong password
    await page.fill('input[type="password"], input[name="password"]', 'StrongPassword123!');

    // Password strength should improve
    await expect(page.locator('text=/password.*strong/i, .password-strength')).toBeVisible({ timeout: 3000 });
  });

  test('should handle session timeout gracefully', async ({ page }) => {
    // Login first
    await page.goto('/login');
    await page.fill('input[type="email"], input[name="email"]', testUser.email);
    await page.fill('input[type="password"], input[name="password"]', testUser.password);
    await page.click('button[type="submit"], button:has-text("sign in"), button:has-text("login")');

    await expect(page).toHaveURL(/.*\/(dashboard|home|app)/, { timeout: 15000 });

    // Simulate session expiry by clearing cookies or local storage
    await page.evaluate(() => {
      localStorage.clear();
      sessionStorage.clear();
    });

    // Try to access protected content
    await page.goto('/dashboard');

    // Should redirect to login with appropriate message
    await expect(page).toHaveURL(/.*\/(login|auth)/, { timeout: 10000 });
    await expect(page.locator('text=/session.*expired/i, text=/please.*login/i')).toBeVisible({ timeout: 5000 });
  });

  test.afterAll(async ({ browser }) => {
    // Cleanup: Delete test user if needed
    // This would typically involve making an API call to clean up test data
    console.log('Cleanup: Test user data should be cleaned up');
  });
});
