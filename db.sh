#!/bin/bash

PGCTL="/opt/homebrew/opt/postgresql@18/bin/pg_ctl"

PRIMARY_DIR="/Users/harysrifai/data5006"
SECONDARY_DIR="/Users/harysrifai/data5008"

PRIMARY_PORT=5006
SECONDARY_PORT=5008

check_status() {

    clear

    echo "======================================"
    echo "         INFRASTRUCTURE STATUS"
    echo "======================================"

    echo ""
    echo "PRIMARY PostgreSQL ($PRIMARY_PORT)"
    echo "--------------------------------------"
    $PGCTL -D $PRIMARY_DIR status

    echo ""
    echo "SECONDARY PostgreSQL ($SECONDARY_PORT)"
    echo "--------------------------------------"
    $PGCTL -D $SECONDARY_DIR status

    echo ""
    echo "REPLICATION STATUS"
    echo "--------------------------------------"

    psql -p $PRIMARY_PORT -U harysrifai postgres -c "
    SELECT
        application_name,
        client_addr,
        state,
        sync_state
    FROM pg_stat_replication;
    " 2>/dev/null

    echo ""
    echo "STANDBY RECOVERY STATUS"
    echo "--------------------------------------"

    psql -p $SECONDARY_PORT -U harysrifai postgres -c "
    SELECT pg_is_in_recovery();
    " 2>/dev/null

    echo ""
    echo "REDIS STATUS"
    echo "--------------------------------------"

    if redis-cli ping >/dev/null 2>&1
    then
        echo "RUNNING"
        redis-cli ping
    else
        echo "STOPPED"
    fi

    echo ""
    echo "PORT LISTENING"
    echo "--------------------------------------"

    lsof -iTCP:$PRIMARY_PORT -sTCP:LISTEN
    lsof -iTCP:$SECONDARY_PORT -sTCP:LISTEN
    lsof -iTCP:6379 -sTCP:LISTEN

    echo ""
}

start_primary() {
    echo "Starting Primary..."
    $PGCTL -D $PRIMARY_DIR start
}

stop_primary() {
    echo "Stopping Primary..."
    $PGCTL -D $PRIMARY_DIR stop
}

restart_primary() {
    echo "Restarting Primary..."
    $PGCTL -D $PRIMARY_DIR restart
}

start_secondary() {
    echo "Starting Secondary..."
    $PGCTL -D $SECONDARY_DIR start
}

stop_secondary() {
    echo "Stopping Secondary..."
    $PGCTL -D $SECONDARY_DIR stop
}

restart_secondary() {
    echo "Restarting Secondary..."
    $PGCTL -D $SECONDARY_DIR restart
}

start_redis() {
    brew services start redis
}

stop_redis() {
    brew services stop redis
}

restart_redis() {
    brew services restart redis
}

start_all() {

    echo "Starting Primary..."
    $PGCTL -D $PRIMARY_DIR start

    sleep 3

    echo "Starting Secondary..."
    $PGCTL -D $SECONDARY_DIR start

    sleep 3

    echo "Starting Redis..."
    brew services start redis

    echo ""
    echo "ALL SERVICES STARTED"
}

stop_all() {

    echo "Stopping Redis..."
    brew services stop redis

    echo "Stopping Secondary..."
    $PGCTL -D $SECONDARY_DIR stop

    echo "Stopping Primary..."
    $PGCTL -D $PRIMARY_DIR stop

    echo ""
    echo "ALL SERVICES STOPPED"
}

restart_all() {

    echo "Restarting Redis..."
    brew services restart redis

    echo "Restarting Primary..."
    $PGCTL -D $PRIMARY_DIR restart

    sleep 3

    echo "Restarting Secondary..."
    $PGCTL -D $SECONDARY_DIR restart

    echo ""
    echo "ALL SERVICES RESTARTED"
}

while true
do

clear

echo "======================================"
echo " INFRASTRUCTURE MANAGER"
echo "======================================"
echo "1.  Start Primary PostgreSQL"
echo "2.  Stop Primary PostgreSQL"
echo "3.  Restart Primary PostgreSQL"
echo ""
echo "4.  Start Secondary PostgreSQL"
echo "5.  Stop Secondary PostgreSQL"
echo "6.  Restart Secondary PostgreSQL"
echo ""
echo "7.  Start Redis"
echo "8.  Stop Redis"
echo "9.  Restart Redis"
echo ""
echo "10. Start All"
echo "11. Stop All"
echo "12. Restart All"
echo ""
echo "13. Check Status"
echo ""
echo "0. Exit"
echo "======================================"

read -p "Select Menu : " menu

case $menu in

1)
start_primary
;;

2)
stop_primary
;;

3)
restart_primary
;;

4)
start_secondary
;;

5)
stop_secondary
;;

6)
restart_secondary
;;

7)
start_redis
;;

8)
stop_redis
;;

9)
restart_redis
;;

10)
start_all
;;

11)
stop_all
;;

12)
restart_all
;;

13)
check_status
;;

0)
exit 0
;;

*)
echo "Invalid Menu"
;;

esac

echo ""
read -p "Press ENTER to continue..."
done
