#!/bin/bash

# Script to easily set game test states
# Usage: sh state.sh <GAME_ID> <TEST_STATE>
# Example: sh state.sh MAKH NightRound

# Default server URL (can be overridden with STATE_SERVER_URL environment variable)
SERVER_URL=${STATE_SERVER_URL:-"http://localhost:3002"}

GAME_ID=$1
TEST_STATE=$2

echo "Setting game $GAME_ID to state: $TEST_STATE"
echo "Server: $SERVER_URL"

# Make the API call
response=$(curl -s -w "\n%{http_code}" -X POST "$SERVER_URL/game/$GAME_ID/test-state" \
    -H 'Content-Type: application/json' \
    -d "{\"test_state\":\"$TEST_STATE\"}")

# Extract response body and status code
http_code=$(echo "$response" | tail -n1)
response_body=$(echo "$response" | head -n -1)

# Check if the request was successful
if [ "$http_code" -eq 200 ]; then
    echo "✅ Success! Game state updated."
    # Try to parse and display the message if it's JSON
    if command -v jq >/dev/null 2>&1; then
        message=$(echo "$response_body" | jq -r '.message // empty' 2>/dev/null)
        if [ -n "$message" ]; then
            echo "   $message"
        fi
    fi
elif [ "$http_code" -eq 404 ]; then
    echo "❌ Error: Game '$GAME_ID' not found."
elif [ "$http_code" -eq 400 ]; then
    echo "❌ Error: Invalid test state '$TEST_STATE' or game cannot be modified."
else
    echo "❌ Error: HTTP $http_code"
    if [ -n "$response_body" ]; then
        echo "   Response: $response_body"
    fi
fi

exit 0