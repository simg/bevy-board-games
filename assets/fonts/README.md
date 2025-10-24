# Font Setup Instructions

## Required Fonts

The Board Games application requires the FiraSans font family for UI elements.

### Option 1: Download from Google Fonts (Recommended)

1. Visit https://fonts.google.com/specimen/Fira+Sans
2. Click "Download family"
3. Extract the zip file
4. Copy these files to `assets/fonts/`:
   - `FiraSans-Bold.ttf`
   - `FiraSans-Regular.ttf`

### Option 2: Use System Font (Temporary)

If you want to test without downloading fonts, you can use Bevy's default font temporarily by modifying the UI code to not load the custom font.

### Verification

After adding fonts, verify the files are in place:

```bash
ls -la assets/fonts/
```

You should see:

- FiraSans-Bold.ttf
- FiraSans-Regular.ttf
