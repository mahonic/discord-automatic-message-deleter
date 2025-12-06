-- Add up migration script here
CREATE TABLE user_presence_history (
    id BIGSERIAL,
    observation_time TIMESTAMP WITH TIME ZONE NOT NULL now(),
    guild_id BIGINT NOT NULL,
    user_id BIGINT NOT NULL,
    present_on_guild BOOLEAN NOT NULL,
)