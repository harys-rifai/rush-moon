package main

import (
	"fmt"
	"log"
	"net/http"
	"net/url"
	"os"
	"strings"
	"time"

	"github.com/harys-rifai/moonlight-mon"
	"github.com/harys-rifai/moonlight-mon/internal/ghupdate"
	"github.com/harys-rifai/moonlight-mon/internal/hub"
	_ "github.com/harys-rifai/moonlight-mon/internal/migrations"

	_ "github.com/jackc/pgx/v5/stdlib"
	"github.com/pocketbase/dbx"
	"github.com/pocketbase/pocketbase"
	"github.com/pocketbase/pocketbase/core"
	"github.com/pocketbase/pocketbase/plugins/migratecmd"
	"github.com/spf13/cobra"
)

func main() {
	// Use the configured dashboard timezone for server-side dates (logs, schedules).
	initTimezone()

	// handle health check first to prevent unneeded execution
	if len(os.Args) > 3 && os.Args[1] == "health" {
		url := os.Args[3]
		if err := checkHealth(url); err != nil {
			log.Fatal(err)
		}
		fmt.Print("ok")
		return
	}

	baseApp := getBaseApp()

	// The update command doesn't use the database, so run it without bootstrapping
	// PocketBase. Bootstrapping would create the data dir relative to the working
	// directory and open the database as the updater's user (usually root).
	if isUpdateCmd(baseApp.RootCmd, os.Args[1:]) {
		if err := baseApp.RootCmd.Execute(); err != nil {
			log.Fatal(err)
		}
		return
	}

	hub := hub.NewHub(baseApp)
	if err := hub.StartHub(); err != nil {
		log.Fatal(err)
	}
}

// initTimezone points time.Local at APP_TIMEZONE (default Asia/Jakarta) so server
// logs and schedules use the same clock as the dashboard. Records stay in UTC.
func initTimezone() {
	name := strings.TrimSpace(os.Getenv("APP_TIMEZONE"))
	if name == "" {
		name = strings.TrimSpace(os.Getenv("TZ"))
	}
	if name == "" {
		name = "Asia/Jakarta"
	}
	loc, err := time.LoadLocation(name)
	if err != nil {
		log.Printf("invalid APP_TIMEZONE %q, falling back to Asia/Jakarta: %v", name, err)
		if loc, err = time.LoadLocation("Asia/Jakarta"); err != nil {
			return
		}
	}
	time.Local = loc
}

// getBaseApp creates a new PocketBase app with the default config
func getBaseApp() *pocketbase.PocketBase {
	isDev := os.Getenv("ENV") == "dev"

	// Get database URL from environment
	databaseURL := os.Getenv("DATABASE_URL")
	if databaseURL == "" {
		databaseURL = os.Getenv("POSTGRES_URL")
	}
	if databaseURL == "" {
		databaseURL = os.Getenv("MOONLIGHT_HUB_DATABASE_URL")
	}
	if databaseURL == "" {
		databaseURL = os.Getenv("BESZEL_HUB_DATABASE_URL")
	}

	// Moonlight runs on PostgreSQL only. Fail fast instead of silently creating a
	// local SQLite file when the environment is missing DATABASE_URL.
	if databaseURL == "" {
		log.Fatalf("%s requires a PostgreSQL DATABASE_URL; SQLite is not supported", moonlight.AppName)
	}
	// ensurePostgresFunctions creates the pgcrypto extension and uuid_generate_v7
	// function before migrations run, since CREATE EXTENSION cannot reliably run
	// inside the migration transaction.
	if err := ensurePostgresFunctions(databaseURL); err != nil {
		log.Fatalf("failed to ensure postgres functions: %v", err)
	}

	baseApp := pocketbase.NewWithConfig(pocketbase.Config{
		DefaultDataDir: moonlight.AppName + "_data",
		DefaultDev:     isDev,
		DBConnect:      dbConnect(databaseURL),
	})
	baseApp.RootCmd.Version = moonlight.Version
	baseApp.RootCmd.Use = moonlight.AppName
	baseApp.RootCmd.Short = ""
	// add update command
	updateCmd := &cobra.Command{
		Use:    "update",
		Short:  "Update " + moonlight.AppName + " to the latest version",
		Run:    hub.Update,
		Hidden: ghupdate.SelfUpdateDisabled,
	}
	baseApp.RootCmd.AddCommand(updateCmd)
	// add health command
	baseApp.RootCmd.AddCommand(newHealthCmd())

	// enable auto creation of migration files when making collection changes in the Admin UI
	migratecmd.MustRegister(baseApp, baseApp.RootCmd, migratecmd.Config{
		Automigrate: isDev,
		Dir:         "../../migrations",
	})

	return baseApp
}

// isUpdateCmd reports whether args resolve to the update command.
func isUpdateCmd(rootCmd *cobra.Command, args []string) bool {
	cmd, _, err := rootCmd.Find(args)
	return err == nil && cmd.Name() == "update"
}

func newHealthCmd() *cobra.Command {
	var baseURL string

	healthCmd := &cobra.Command{
		Use:   "health",
		Short: "Check health of running hub",
		Run: func(cmd *cobra.Command, args []string) {
			if err := checkHealth(baseURL); err != nil {
				log.Fatal(err)
			}
			os.Exit(0)
		},
	}
	healthCmd.Flags().StringVar(&baseURL, "url", "", "base URL")
	healthCmd.MarkFlagRequired("url")
	return healthCmd
}

// checkHealth checks the health of the hub.
func checkHealth(baseURL string) error {
	client := &http.Client{
		Timeout: time.Second * 3,
	}
	healthURL := baseURL + "/api/health"
	resp, err := client.Get(healthURL)
	if err != nil {
		return err
	}
	defer resp.Body.Close()

	if resp.StatusCode != 200 {
		return fmt.Errorf("%s returned status %d", healthURL, resp.StatusCode)
	}
	return nil
}

// dbConnect returns a DBConnectFunc that always opens the configured PostgreSQL
// database. SQLite is intentionally rejected: Moonlight stores everything in
// PostgreSQL so backups, HA and observability stay consistent.
func dbConnect(databaseURL string) core.DBConnectFunc {
	return func(_ string) (*dbx.DB, error) {
		parsedURL, err := url.Parse(databaseURL)
		if err != nil {
			return nil, fmt.Errorf("invalid DATABASE_URL: %w", err)
		}
		switch strings.ToLower(parsedURL.Scheme) {
		case "postgres", "postgresql":
			return dbx.Open("pgx", databaseURL)
		case "sqlite", "file":
			return nil, fmt.Errorf("SQLite (%q) is not supported; set DATABASE_URL to a postgres:// URL", parsedURL.Scheme)
		default:
			return nil, fmt.Errorf("unsupported database scheme %q in DATABASE_URL; use postgres://", parsedURL.Scheme)
		}
	}
}

// ensurePostgresFunctions creates the pgcrypto extension and uuid_generate_v7
// function before migrations run, since CREATE EXTENSION cannot reliably run
// inside the migration transaction.
func ensurePostgresFunctions(databaseURL string) error {
	if databaseURL == "" {
		return nil
	}

	parsedURL, err := url.Parse(databaseURL)
	if err != nil {
		return err
	}

	scheme := strings.ToLower(parsedURL.Scheme)
	if scheme != "postgres" && scheme != "postgresql" {
		return nil
	}

	db, err := dbx.Open("pgx", databaseURL)
	if err != nil {
		return fmt.Errorf("open postgres for extension setup: %w", err)
	}
	defer db.Close()

	if _, err := db.NewQuery(`CREATE EXTENSION IF NOT EXISTS "pgcrypto"`).Execute(); err != nil {
		return fmt.Errorf("create pgcrypto extension: %w", err)
	}

	// gen_random_bytes_safe generates random bytes using only core PostgreSQL
	// functions (md5, random, clock_timestamp) that are available without any
	// extensions. This avoids depending on pgcrypto's gen_random_bytes or the
	// gen_random_uuid function, which may be missing on older PostgreSQL
	// versions or forks.
	if _, err := db.NewQuery(`
		CREATE OR REPLACE FUNCTION gen_random_bytes_safe(length integer)
		RETURNS bytea
		LANGUAGE SQL
		IMMUTABLE
		AS $$
		SELECT substring(
			decode(
				string_agg(
					md5(random()::text || clock_timestamp()::text || g),
					''
					ORDER BY g
				),
				'hex'
			) from 1 for length
		)
		FROM generate_series(1, (length + 15) / 16) AS g
		$$;
	`).Execute(); err != nil {
		return fmt.Errorf("create gen_random_bytes_safe: %w", err)
	}

	_, err = db.NewQuery(`
		CREATE COLLATION IF NOT EXISTS "nocase" (
			provider = icu,
			locale = 'und-u-ks-level2',
			deterministic = false
		);

		CREATE OR REPLACE FUNCTION hex(data bytea)
		RETURNS text
		LANGUAGE SQL
		IMMUTABLE
		AS $$
		SELECT encode(data, 'hex')
		$$;

		CREATE OR REPLACE FUNCTION randomblob(length integer)
		RETURNS bytea
		LANGUAGE SQL
		IMMUTABLE
		AS $$
		SELECT gen_random_bytes_safe(length)
		$$;

		CREATE OR REPLACE FUNCTION uuid_generate_v7()
		RETURNS uuid
		LANGUAGE plpgsql
		IMMUTABLE
		AS $$
		BEGIN
			RETURN encode(
				set_bit(
					set_bit(
						overlay(uuid_send(gen_random_uuid())
								placing substring(int8send(floor(extract(epoch from clock_timestamp()) * 1000)::bigint) from 3)
								from 1 for 6
						),
						52, 1
					),
					53, 1
				),
				'hex')::uuid;
		END;
		$$;
	`).Execute()
	return err
}


