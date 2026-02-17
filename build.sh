#!/bin/bash

# Swift HTTP Tester - Cross-platform Build Script

set -e

echo "Building Swift HTTP Tester for multiple platforms..."
echo ""

# Create output directory
mkdir -p dist

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Build for current platform (macOS ARM64)
echo -e "${BLUE}Building for macOS (ARM64)...${NC}"
cargo build --release --target aarch64-apple-darwin
cp target/aarch64-apple-darwin/release/swift dist/swift-macos-arm64
echo -e "${GREEN}✓ Done: dist/swift-macos-arm64${NC}"
echo ""

# Build for macOS Intel (if target installed)
if rustup target list --installed | grep -q "x86_64-apple-darwin"; then
    echo -e "${BLUE}Building for macOS (x86_64)...${NC}"
    cargo build --release --target x86_64-apple-darwin
    cp target/x86_64-apple-darwin/release/swift dist/swift-macos-x64
    echo -e "${GREEN}✓ Done: dist/swift-macos-x64${NC}"
    echo ""

    # Create universal binary for macOS
    echo -e "${BLUE}Creating universal macOS binary...${NC}"
    lipo -create -output dist/swift-macos-universal dist/swift-macos-arm64 dist/swift-macos-x64
    echo -e "${GREEN}✓ Done: dist/swift-macos-universal${NC}"
    echo ""
fi

# Build for Windows (if target installed)
if rustup target list --installed | grep -q "x86_64-pc-windows-msvc"; then
    echo -e "${BLUE}Building for Windows (x86_64)...${NC}"
    cargo build --release --target x86_64-pc-windows-msvc
    cp target/x86_64-pc-windows-msvc/release/swift.exe dist/swift-windows-x64.exe
    echo -e "${GREEN}✓ Done: dist/swift-windows-x64.exe${NC}"
    echo ""
fi

# Build for Linux (if target installed)
if rustup target list --installed | grep -q "x86_64-unknown-linux-gnu"; then
    echo -e "${BLUE}Building for Linux (x86_64)...${NC}"
    cargo build --release --target x86_64-unknown-linux-gnu
    cp target/x86_64-unknown-linux-gnu/release/swift dist/swift-linux-x64
    echo -e "${GREEN}✓ Done: dist/swift-linux-x64${NC}"
    echo ""
fi

echo -e "${GREEN}All builds complete!${NC}"
echo "Binaries are in the 'dist' directory:"
ls -lh dist/
