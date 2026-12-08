INSERT INTO friends (user_id, friend_id, status, auto_delete)
SELECT source.friend_id, source.user_id, 'accepted', source.auto_delete
FROM friends AS source
LEFT JOIN friends AS reciprocal
    ON reciprocal.user_id = source.friend_id AND reciprocal.friend_id = source.user_id
LEFT JOIN user_blocks AS forward_block
    ON forward_block.user_id = source.user_id AND forward_block.blocked_id = source.friend_id
LEFT JOIN user_blocks AS reverse_block
    ON reverse_block.user_id = source.friend_id AND reverse_block.blocked_id = source.user_id
WHERE source.user_id = ? AND source.friend_id = ? AND source.status = 'accepted'
    AND reciprocal.id IS NULL
    AND forward_block.user_id IS NULL AND reverse_block.user_id IS NULL;
