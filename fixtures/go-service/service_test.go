package service

import "testing"

func TestAuthorizeOwner(t *testing.T) {
	if err := Authorize(Request{ActorID: "a", OwnerID: "a"}); err != nil {
		t.Fatalf("owner was rejected: %v", err)
	}
}
