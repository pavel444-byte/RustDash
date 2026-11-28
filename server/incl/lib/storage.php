<?php

/** Write in the same directory, then publish the complete file with rename. */
function gdpsWriteFile(string $path, string $data): void
{
    $temporary = tempnam(dirname($path), '.gdps-');
    if ($temporary === false) {
        throw new RuntimeException('Cannot create temporary GDPS data file');
    }
    try {
        if (file_put_contents($temporary, $data) !== strlen($data) || !rename($temporary, $path)) {
            throw new RuntimeException('Cannot write GDPS data file');
        }
    } finally {
        if (is_file($temporary)) unlink($temporary);
    }
}
