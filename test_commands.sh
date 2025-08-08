#!/bin/bash

echo "Testing Sentinel Proxy Server"
echo "=============================="

echo ""
echo "1. Testing with Human User-Agent:"
curl -H "User-Agent: Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36" http://localhost:8000

echo ""
echo ""
echo "2. Testing with LLM Agent User-Agent:"
curl -H "User-Agent: Claude/1.0 (anthropic-ai)" http://localhost:8000

echo ""
echo ""
echo "Test completed!" 