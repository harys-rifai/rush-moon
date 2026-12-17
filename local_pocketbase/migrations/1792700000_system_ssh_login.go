package migrations

import (
	"fmt"

	"github.com/pocketbase/pocketbase/core"
)

func init() {
	core.SystemMigrations.Register(func(txApp core.App) error {
		col, err := txApp.FindCollectionByNameOrId("systems")
		if err != nil {
			return fmt.Errorf("failed to find systems collection: %w", err)
		}

		// connection_method: agent | ssh | telnet
		col.Fields.Add(&core.SelectField{
			Name:     "connection_method",
			Required: false,
			Hidden:   false,
			Values:   []string{"agent", "ssh", "telnet"},
		})

		// ssh_user: username for SSH login
		col.Fields.Add(&core.TextField{
			Name:     "ssh_user",
			Required: false,
			Hidden:   false,
		})

		// ssh_password: password for SSH login (hidden)
		col.Fields.Add(&core.PasswordField{
			Name:     "ssh_password",
			Required: false,
			Hidden:   true,
		})

		return txApp.Save(col)
	}, func(txApp core.App) error {
		col, err := txApp.FindCollectionByNameOrId("systems")
		if err != nil {
			return fmt.Errorf("failed to find systems collection: %w", err)
		}

		col.Fields.RemoveByName("connection_method")
		col.Fields.RemoveByName("ssh_user")
		col.Fields.RemoveByName("ssh_password")

		return txApp.Save(col)
	})
}
