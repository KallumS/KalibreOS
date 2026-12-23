import QtQuick

// A press. However slowly it's made, letting go inside is what counts: Qt's
// own gives up on one held for more than 0.8 s.
TapHandler {
    longPressThreshold: 0
    gesturePolicy: TapHandler.ReleaseWithinBounds
}
