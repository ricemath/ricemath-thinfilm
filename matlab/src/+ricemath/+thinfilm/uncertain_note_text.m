function out = uncertain_note_text(note)
    % UNCERTAIN_NOTE_TEXT Return the C text for a signed 32-bit note code.
    % The low byte selects the kind; the encoded input position is ignored.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_thinfilm_mex('uncertain_note_text', note);
end
