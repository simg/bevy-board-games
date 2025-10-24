# Deploying to GitHub Pages

This project is automatically deployed to GitHub Pages using GitHub Actions.

## Setup Instructions

1. **Enable GitHub Pages in your repository**:

   - Go to your repository on GitHub
   - Navigate to **Settings** → **Pages**
   - Under **Source**, select **GitHub Actions**

2. **Push the workflow to GitHub**:

   ```bash
   git add .github/workflows/deploy.yml
   git commit -m "Add GitHub Pages deployment workflow"
   git push
   ```

3. **Monitor the deployment**:
   - Go to the **Actions** tab in your repository
   - Watch the workflow run and deploy
   - Once complete, your site will be live!

## Accessing Your Game

Your game will be available at:

```
https://<your-username>.github.io/<repo-name>/
```

For example, if your username is `sgardner` and your repo is `bevy-board`:

```
https://sgardner.github.io/bevy-board/
```

## Manual Deployment

If you need to manually trigger a deployment:

1. Go to the **Actions** tab
2. Select the "Deploy to GitHub Pages" workflow
3. Click **Run workflow**

## Local Testing

Before pushing, you can test the WASM build locally:

```bash
# Build the WASM version
./build-wasm.sh

# Serve locally
cd www && python -m http.server 8000

# Open http://localhost:8000 in your browser
```

## Troubleshooting

### Workflow fails on wasm-bindgen version mismatch

If you see errors about version mismatches, update your `Cargo.toml` to pin the wasm-bindgen version:

```toml
[dependencies]
wasm-bindgen = "0.2.93"  # Match the CLI version
```

### Assets not loading

Make sure your `assets/` folder contains all required files and the build script copies them to `www/assets/`.

### Page shows 404

Ensure GitHub Pages is configured to use **GitHub Actions** as the source, not a branch.
