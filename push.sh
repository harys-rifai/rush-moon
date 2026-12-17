#!/bin/bash
# push.sh - Script to push to GitHub remote

# Change to the directory containing the Rush monorepo
cd "$(dirname "$0")"

echo "=== Pushing to GitHub Repository ==="
echo "Repository: origin/https://github.com/harys-rifai/rush-moon.git"
echo ""

echo "Adding all changes..."
git add -A

echo "Committing changes..."
git commit -m "Update Rush monorepo with Go applications - $(date +%Y-%m-%d)"

echo "Setting branch to main and pushing..."
git branch -M main
git push -u origin main

echo ""
echo "=== Push Complete ==="
echo "Your changes have been pushed to https://github.com/harys-rifai/rush-moon.git"
echo "Branch: main"
echo "Remote: origin"
