package com.saksham.poker.server.io;

import com.saksham.poker.common.exception.StorageException;
import com.saksham.poker.server.room.RoomTimings;
import java.io.IOException;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.Optional;
import java.util.Properties;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * The server's settings, read once at startup from {@code server.properties}. Any setting left out
 * of the file keeps its default, and the defaults match {@code docker-compose.yml}.
 */
public final class ServerConfig {

    private static final Logger log = LoggerFactory.getLogger(ServerConfig.class);

    /** System property naming the settings file; the server's start command sets it. */
    public static final String FILE_PROPERTY = "holdem.config";
    /** System property naming the folder for logs and hand histories; also set by the start command. */
    public static final String DATA_PROPERTY = "holdem.data";

    /** System property holding the port Tomcat listens on, when the start command chose it. */
    public static final String PORT_PROPERTY = "holdem.port";

    private final String dbUrl;
    private final String dbUser;
    private final String dbPassword;
    private final int dbPoolSize;
    private final int httpPort;
    private final int discoveryPort;
    private final Duration tokenLifetime;
    private final RoomTimings roomTimings;
    private final int botThinkMinMs;
    private final int botThinkMaxMs;
    private final Optional<Path> blueprintAbstraction;
    private final Optional<Path> blueprintStrategy;
    private final int blueprintResolve;
    private final boolean blueprintAdapt;
    private final int blueprintTurn;
    private final boolean blueprintTurnSafe;

    /** Builds the settings from properties, using the default for anything missing. */
    public ServerConfig(Properties properties) {
        this.dbUrl = properties.getProperty("db.url", "jdbc:postgresql://localhost:5433/holdem").trim();
        this.dbUser = properties.getProperty("db.user", "holdem").trim();
        this.dbPassword = properties.getProperty("db.password", "holdem");
        this.dbPoolSize = number(properties, "db.pool.size", 5, 1, 50);
        // The start command knows the port Tomcat was really given, so it wins over the file.
        this.httpPort = Integer.getInteger(PORT_PROPERTY, number(properties, "http.port", 8080, 1, 65535));
        this.discoveryPort = number(properties, "discovery.port", 8888, 1, 65535);
        this.tokenLifetime = Duration.ofDays(number(properties, "token.days", 7, 1, 365));
        this.roomTimings = new RoomTimings(
                number(properties, "hand.delay.ms", 3_000, 0, 60_000),
                number(properties, "runout.pause.ms", 1_000, 0, 10_000),
                number(properties, "reconnect.grace.seconds", 60, 0, 3_600) * 1_000L,
                number(properties, "room.idle.minutes", 30, 1, 24 * 60) * 60_000L);
        this.botThinkMinMs = number(properties, "bot.think.min.ms", 800, 0, 60_000);
        this.botThinkMaxMs = Math.max(botThinkMinMs, number(properties, "bot.think.max.ms", 2_500, 0, 60_000));
        this.blueprintAbstraction = path(properties, "blueprint.abstraction");
        this.blueprintStrategy = path(properties, "blueprint.strategy");
        this.blueprintResolve = number(properties, "blueprint.resolve.iterations", 200, 0, 5_000);
        this.blueprintAdapt = flag(properties, "blueprint.adapt", true);
        this.blueprintTurn = number(properties, "blueprint.turn.iterations", 0, 0, 1_000);
        this.blueprintTurnSafe = flag(properties, "blueprint.turn.safe", true);
    }

    private static boolean flag(Properties properties, String key, boolean fallback) {
        String text = properties.getProperty(key);
        if (text == null || text.isBlank()) {
            return fallback;
        }
        return switch (text.trim().toLowerCase(java.util.Locale.ROOT)) {
            case "true", "yes", "on" -> true;
            case "false", "no", "off" -> false;
            default -> throw new IllegalArgumentException(key + " must be true or false, not " + text.trim() + ".");
        };
    }

    private static Optional<Path> path(Properties properties, String key) {
        String text = properties.getProperty(key);
        return text == null || text.isBlank() ? Optional.empty() : Optional.of(Path.of(text.trim()));
    }

    /**
     * Reads the file named by the {@value #FILE_PROPERTY} system property, or {@code server.properties}
     * in the working directory. A missing file is not an error: the defaults are used.
     *
     * @throws StorageException if the file exists but cannot be read
     */
    public static ServerConfig load() {
        return load(Path.of(System.getProperty(FILE_PROPERTY, "server.properties")));
    }

    /** As {@link #load()}, for a given file. */
    public static ServerConfig load(Path file) {
        Properties properties = new Properties();
        if (!Files.isRegularFile(file)) {
            log.info("No settings file at {}; using the default settings", file.toAbsolutePath());
            return new ServerConfig(properties);
        }
        try (Reader reader = Files.newBufferedReader(file, StandardCharsets.UTF_8)) {
            properties.load(reader);
        } catch (IOException | IllegalArgumentException e) {
            throw new StorageException("Could not read the settings file " + file.toAbsolutePath()
                    + ". Check that it is a readable properties file.", e);
        }
        log.info("Settings read from {}", file.toAbsolutePath());
        return new ServerConfig(properties);
    }

    private static int number(Properties properties, String key, int fallback, int min, int max) {
        String text = properties.getProperty(key);
        if (text == null || text.isBlank()) {
            return fallback;
        }
        int value;
        try {
            value = Integer.parseInt(text.trim());
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException(
                    "The setting " + key + " must be a whole number, but was \"" + text + "\".", e);
        }
        if (value < min || value > max) {
            throw new IllegalArgumentException(
                    "The setting " + key + " must be from " + min + " to " + max + ", but was " + value + ".");
        }
        return value;
    }

    public String dbUrl() {
        return dbUrl;
    }

    public String dbUser() {
        return dbUser;
    }

    public String dbPassword() {
        return dbPassword;
    }

    /** The most database connections kept open at once. */
    public int dbPoolSize() {
        return dbPoolSize;
    }

    /** The port Tomcat listens on, used to tell players where to connect. */
    public int httpPort() {
        return httpPort;
    }

    /** The UDP port for "Find server" on the LAN. */
    public int discoveryPort() {
        return discoveryPort;
    }

    /** How long a login lasts. */
    public Duration tokenLifetime() {
        return tokenLifetime;
    }

    /** The folder the server writes its files under: logs, hand histories and unsaved hands. */
    public Path dataFolder() {
        return Path.of(System.getProperty(DATA_PROPERTY, "data"));
    }

    /** The shortest pause a computer player takes before acting, in milliseconds. */
    public int botThinkMinMs() {
        return botThinkMinMs;
    }

    /** The longest pause a computer player takes before acting; never less than the shortest. */
    public int botThinkMaxMs() {
        return botThinkMaxMs;
    }

    /** The trainer's card abstraction file for Expert bots, if the server was given one. */
    public Optional<Path> blueprintAbstraction() {
        return blueprintAbstraction;
    }

    /** The trainer's strategy file for Expert bots, if the server was given one. */
    public Optional<Path> blueprintStrategy() {
        return blueprintStrategy;
    }

    /** Iterations Expert bots spend re-solving the river; 0 plays the river buckets instead. */
    public int blueprintResolveIterations() {
        return blueprintResolve;
    }

    /** Iterations Expert bots spend re-solving the turn and river from the turn; 0 plays the turn buckets. */
    public int blueprintTurnIterations() {
        return blueprintTurn;
    }

    /** Whether Expert bots' turn search is safe re-solving (Maxmargin), trusting nothing about the opponent's range. */
    public boolean blueprintTurnSafe() {
        return blueprintTurnSafe;
    }

    /** Whether Expert bots bend the blueprint toward each opponent's habits ({@code blueprint.adapt}). */
    public boolean blueprintAdapt() {
        return blueprintAdapt;
    }

    /** The waits rooms use between hands, during run-outs and after a disconnect. */
    public RoomTimings roomTimings() {
        return roomTimings;
    }
}
