package service

import "errors"

var ErrForbidden = errors.New("forbidden")

type Request struct {
	ActorID string
	OwnerID string
}

func Authorize(request Request) error {
	if request.ActorID == "" || request.ActorID != request.OwnerID {
		return ErrForbidden
	}
	return nil
}
