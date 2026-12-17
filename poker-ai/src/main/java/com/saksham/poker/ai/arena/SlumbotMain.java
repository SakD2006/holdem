package com.saksham.poker.ai.arena;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.saksham.poker.ai.BotStrategy;
import com.saksham.poker.ai.Strategies;
import com.saksham.poker.ai.blueprint.AbstractionData;
import com.saksham.poker.ai.blueprint.BlueprintTable;
import com.saksham.poker.ai.blueprint.Parallel;
import java.io.BufferedWriter;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.time.Duration;
import java.util.Random;
import java.util.concurrent.ForkJoinPool;
import java.util.stream.IntStream;

/**
 * Plays the Expert bot against Slumbot, the 2018 computer poker champion, through Slumbot's public
 * API: blinds 50/100, 200 big blinds deep, stacks reset every hand. Every hand is appended to a log
 * as one JSON line, so a match can be re-scored later.
 *
 * <pre>
 * SlumbotMain --abstraction FILE --blueprint FILE --hands 1000 [--log runs/slumbot.jsonl]
 *             [--resolve 200] [--turn 100] [--safe yes] [--threads all] [--seed 1] [--pause-ms 0]
 *             [--username NAME]   (password from the environment variable SLUMBOT_PASSWORD)
 * </pre>
 *
 * <p>The blueprint was trained 100 big blinds deep; at Slumbot's 200 its bets are mapped onto the
 * tree by their share of the pot, so results are for a strategy playing a deeper game than it learned.
 */
public final class SlumbotMain {

    private static final String BASE = "https://slumbot.com/slumbot/api";

    private SlumbotMain() {
    }

    /** The real server, one request at a time, with a few retries for network failures. */
    static final class Http implements SlumbotApi {
        private static final ObjectMapper JSON = new ObjectMapper();
        private final HttpClient client = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(20)).build();
        private final long pauseMillis;

        Http(long pauseMillis) {
            this.pauseMillis = pauseMillis;
        }

        private JsonNode post(String path, Object body) throws IOException {
            HttpRequest request = HttpRequest.newBuilder(URI.create(BASE + path))
                    .timeout(Duration.ofSeconds(60))
                    .header("Content-Type", "application/json")
                    .POST(HttpRequest.BodyPublishers.ofString(JSON.writeValueAsString(body)))
                    .build();
            IOException last = null;
            for (int attempt = 0; attempt < 4; attempt++) {
                try {
                    if (pauseMillis > 0 || attempt > 0) {
                        Thread.sleep(pauseMillis + 2000L * attempt);
                    }
                    HttpResponse<String> response = client.send(request,
                            HttpResponse.BodyHandlers.ofString(StandardCharsets.UTF_8));
                    if (response.statusCode() >= 500) {
                        last = new IOException("HTTP " + response.statusCode() + " from " + path);
                        continue;
                    }
                    return JSON.readTree(response.body());
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                    throw new IOException("Interrupted", e);
                } catch (IOException e) {
                    last = e;
                }
            }
            throw last;
        }

        @Override
        public JsonNode newHand(String token) throws IOException {
            return post("/new_hand", token == null ? java.util.Map.of() : java.util.Map.of("token", token));
        }

        @Override
        public JsonNode act(String token, String incr) throws IOException {
            return post("/act", java.util.Map.of("token", token, "incr", incr));
        }

        @Override
        public JsonNode login(String username, String password) throws IOException {
            return post("/login", java.util.Map.of("username", username, "password", password));
        }
    }

    public static void main(String[] args) throws IOException {
        String abstractionFile = null;
        String blueprintFile = null;
        int hands = 0;
        Path log = Path.of("trainer/runs/slumbot.jsonl");
        int resolve = 200;
        int turn = 100;
        boolean safe = true;
        int threads = Runtime.getRuntime().availableProcessors();
        long seed = 1;
        long pause = 0;
        String username = null;
        for (int i = 0; i + 1 < args.length; i += 2) {
            switch (args[i]) {
                case "--abstraction" -> abstractionFile = args[i + 1];
                case "--blueprint" -> blueprintFile = args[i + 1];
                case "--hands" -> hands = Integer.parseInt(args[i + 1]);
                case "--log" -> log = Path.of(args[i + 1]);
                case "--resolve" -> resolve = Integer.parseInt(args[i + 1]);
                case "--turn" -> turn = Integer.parseInt(args[i + 1]);
                case "--safe" -> safe = args[i + 1].equals("yes");
                case "--threads" -> threads = Integer.parseInt(args[i + 1]);
                case "--seed" -> seed = Long.parseLong(args[i + 1]);
                case "--pause-ms" -> pause = Long.parseLong(args[i + 1]);
                case "--username" -> username = args[i + 1];
                default -> throw new IllegalArgumentException("Unknown option " + args[i] + ".");
            }
        }
        if (abstractionFile == null || blueprintFile == null || hands <= 0) {
            throw new IllegalArgumentException("Needs --abstraction FILE, --blueprint FILE and --hands N.");
        }
        if (hands % 2 != 0) {
            System.out.println("Slumbot advises an even number of hands, so each seat is played equally.");
        }
        AbstractionData buckets = AbstractionData.read(ArenaMain.map(abstractionFile));
        BlueprintTable table = BlueprintTable.read(ArenaMain.map(blueprintFile));
        ForkJoinPool pool = new ForkJoinPool(Math.max(1, threads));
        Parallel parallel = threads <= 1 ? Parallel.SEQUENTIAL
                : (count, job) -> pool.submit(() -> IntStream.range(0, count).parallel().forEach(job)).join();
        BotStrategy bot = Strategies.expert(buckets, table, resolve, turn, safe, false, parallel);

        Http api = new Http(pause);
        String token = null;
        if (username != null) {
            String password = System.getenv("SLUMBOT_PASSWORD");
            if (password == null) {
                throw new IllegalArgumentException("Set SLUMBOT_PASSWORD to log in as " + username + ".");
            }
            JsonNode r = api.login(username, password);
            if (r.has("error_msg") || !r.hasNonNull("token")) {
                throw new IOException("Login failed: " + r.path("error_msg").asText("no token"));
            }
            token = r.get("token").asText();
        }
        if (log.getParent() != null) {
            Files.createDirectories(log.getParent());
        }
        long started = System.nanoTime();
        SlumbotMatch.Result result;
        try (BufferedWriter out = Files.newBufferedWriter(log, StandardCharsets.UTF_8, StandardOpenOption.CREATE,
                StandardOpenOption.APPEND)) {
            int[] done = {0};
            result = new SlumbotMatch(api, bot, new Random(seed)).play(hands, token, record -> {
                try {
                    out.write(record.toString());
                    out.newLine();
                    out.flush();
                } catch (IOException e) {
                    throw new UncheckedIOException(e);
                }
                if (++done[0] % 100 == 0) {
                    System.out.printf("%d hands%n", done[0]);
                }
            });
        } finally {
            pool.shutdownNow();
        }
        System.out.printf("%d hands in %.1f min against Slumbot: %+.0f ± %.0f mbb/hand (95%%); log %s%n",
                result.hands(), (System.nanoTime() - started) / 6e10, result.mbbPerHand(), result.margin(), log);
        if (!result.baselines().isEmpty()) {
            System.out.printf("baseline (luck removed by Slumbot, %d hands): %+.0f ± %.0f mbb/hand (95%%)%n",
                    result.baselines().size(), result.baselineMbbPerHand(), result.baselineMargin());
        }
    }
}
