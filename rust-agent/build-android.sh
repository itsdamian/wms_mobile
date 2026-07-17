#!/bin/bash
# Android Cross-Compilation Build Script
# This script compiles the Rust agent for multiple Android architectures

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}=== Android Rust Agent Build Script ===${NC}"

# Check if NDK is installed
if [ -z "$ANDROID_NDK_HOME" ]; then
    echo -e "${RED}Error: ANDROID_NDK_HOME is not set${NC}"
    echo "Please set ANDROID_NDK_HOME to your Android NDK installation path"
    echo "Example: export ANDROID_NDK_HOME=/path/to/android-ndk"
    exit 1
fi

if [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo -e "${RED}Error: ANDROID_NDK_HOME directory does not exist: $ANDROID_NDK_HOME${NC}"
    exit 1
fi

echo -e "${GREEN}Using Android NDK: $ANDROID_NDK_HOME${NC}"

# Add NDK toolchain to PATH
export PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"

# Define target architectures
TARGETS=(
    "aarch64-linux-android"
    "armv7-linux-androideabi"
)

# Optional targets (uncomment if needed)
# TARGETS+=("i686-linux-android")
# TARGETS+=("x86_64-linux-android")

# Install Rust targets if not already installed
echo -e "${YELLOW}Installing Rust targets...${NC}"
for target in "${TARGETS[@]}"; do
    rustup target add "$target" || true
done

# Build for each target
echo -e "${YELLOW}Building for Android targets...${NC}"
for target in "${TARGETS[@]}"; do
    echo -e "${GREEN}Building for $target...${NC}"
    cargo build --target "$target" --release
    
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓ Successfully built for $target${NC}"
    else
        echo -e "${RED}✗ Failed to build for $target${NC}"
        exit 1
    fi
done

# Verify .so files were generated
echo -e "${YELLOW}Verifying generated libraries...${NC}"
for target in "${TARGETS[@]}"; do
    SO_FILE="target/$target/release/librust_agent.so"
    if [ -f "$SO_FILE" ]; then
        SIZE=$(du -h "$SO_FILE" | cut -f1)
        echo -e "${GREEN}✓ $SO_FILE ($SIZE)${NC}"
    else
        echo -e "${RED}✗ Missing: $SO_FILE${NC}"
        exit 1
    fi
done

echo -e "${GREEN}=== Build completed successfully ===${NC}"
echo ""
echo "Generated libraries:"
for target in "${TARGETS[@]}"; do
    echo "  - target/$target/release/librust_agent.so"
done
