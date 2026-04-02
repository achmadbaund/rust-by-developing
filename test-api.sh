#!/bin/bash

# ============================================================
# Merhaba OBS API Test Script
# ============================================================
# This script tests all the API endpoints
# Make sure the server is running before executing this script
# ============================================================

BASE_URL="http://localhost:8080"
JWT_TOKEN=""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo "=================================="
echo "  Merhaba OBS API Test Script"
echo "=================================="
echo ""

# Test 1: Health Check
echo -e "${YELLOW}[1] Testing Health Check...${NC}"
curl -s "$BASE_URL/health" | json_pp || echo "Failed"
echo ""
echo ""

# Test 2: Login
echo -e "${YELLOW}[2] Testing Login...${NC}"
LOGIN_RESPONSE=$(curl -s -X POST "$BASE_URL/api/auth/login" \
  -H "Content-Type: application/json" \
  -d '{
    "fullname": "admin@merhaba.com",
    "password": "admin123"
  }')

echo "$LOGIN_RESPONSE" | json_pp || echo "$LOGIN_RESPONSE"

# Extract JWT token
JWT_TOKEN=$(echo "$LOGIN_RESPONSE" | grep -o '"token":"[^"]*' | cut -d'"' -f4)

if [ -z "$JWT_TOKEN" ]; then
  echo -e "${RED}Failed to get JWT token. Make sure admin user exists.${NC}"
  exit 1
fi

echo -e "${GREEN}JWT Token obtained${NC}"
echo ""
echo ""

# Test 3: Create User
echo -e "${YELLOW}[3] Testing Create User...${NC}"
curl -s -X POST "$BASE_URL/api/admin/users" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -d '{
    "fullname": "Ahmet Yılmaz",
    "email": "ahmet@example.com",
    "password1": "password123",
    "password2": "password123",
    "city": "İstanbul",
    "phone_num": "+905551234567",
    "start_date": "2024-03-15",
    "role_id": 2,
    "status": "Active",
    "gender": "erkek",
    "status_pembayaran": "Paid Off"
  }' | json_pp || echo "Failed"
echo ""
echo ""

# Test 4: List Users
echo -e "${YELLOW}[4] Testing List Users...${NC}"
curl -s "$BASE_URL/api/admin/users?page=1&size=10" \
  -H "Authorization: Bearer $JWT_TOKEN" | json_pp || echo "Failed"
echo ""
echo ""

# Test 5: Create Video
echo -e "${YELLOW}[5] Testing Create Video...${NC}"
curl -s -X POST "$BASE_URL/api/admin/videos" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -d '{
    "lesson_id": 1,
    "topik": "Ders",
    "title": "Turkish Alphabet - Video 1",
    "description": "Learn the Turkish alphabet from A to Z",
    "link": "https://www.youtube.com/watch?v=example"
  }' | json_pp || echo "Failed"
echo ""
echo ""

# Test 6: List Videos
echo -e "${YELLOW}[6] Testing List Videos...${NC}"
curl -s "$BASE_URL/api/admin/videos?page=1&size=10" \
  -H "Authorization: Bearer $JWT_TOKEN" | json_pp || echo "Failed"
echo ""
echo ""

# Test 7: Create Handbook
echo -e "${YELLOW}[7] Testing Create Handbook...${NC}"
curl -s -X POST "$BASE_URL/api/admin/handbooks" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -d '{
    "lesson_id": 1,
    "title": "Turkish Grammar Book - Level A1",
    "description": "Comprehensive grammar guide for beginners",
    "link": "https://drive.google.com/file/d/example"
  }' | json_pp || echo "Failed"
echo ""
echo ""

# Test 8: List Handbooks
echo -e "${YELLOW}[8] Testing List Handbooks...${NC}"
curl -s "$BASE_URL/api/admin/handbooks?page=1&size=10" \
  -H "Authorization: Bearer $JWT_TOKEN" | json_pp || echo "Failed"
echo ""
echo ""

# Test 9: Public Endpoints (No Auth)
echo -e "${YELLOW}[9] Testing Public Audio Endpoint...${NC}"
curl -s "$BASE_URL/api/audio?page=1&size=5" | json_pp || echo "Failed"
echo ""
echo ""

# Test 10: Public Videos Endpoint
echo -e "${YELLOW}[10] Testing Public Videos Endpoint...${NC}"
curl -s "$BASE_URL/api/videos?page=1&size=5" | json_pp || echo "Failed"
echo ""
echo ""

# Test 11: Public Handbooks Endpoint
echo -e "${YELLOW}[11] Testing Public Handbooks Endpoint...${NC}"
curl -s "$BASE_URL/api/handbooks?page=1&size=5" | json_pp || echo "Failed"
echo ""
echo ""

echo "=================================="
echo -e "${GREEN}All tests completed!${NC}"
echo "=================================="
echo ""
echo "Note: Some tests may fail if:"
echo "  - Server is not running"
echo "  - Admin user does not exist"
echo "  - Database tables are empty"
echo ""
echo "Visit Swagger UI at: $BASE_URL/swagger-ui/"
