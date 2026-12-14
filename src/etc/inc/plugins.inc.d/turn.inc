<?php

/*
 * Copyright (C) 2026 Andy
 * All rights reserved.
 */

function turn_enabled()
{
    $model = new \OPNsense\Turn\General();
    return (string)$model->general->enabled === '1';
}

function turn_syslog()
{
    return [
        'turn' => [
            'facility' => ['turnserver', 'os_turn_rs'],
        ],
    ];
}

function turn_services()
{
    $services = [];
    $model = new \OPNsense\Turn\General();
    if ((string)$model->general->enabled !== '1') {
        return $services;
    }

    $configd = [
        'restart' => ['turn service restart'],
        'start' => ['turn service start'],
        'stop' => ['turn service stop'],
    ];

    if ((string)$model->general->engine === 'rust') {
        $services[] = [
            'description' => gettext('STUN/TURN Server (turn-rs)'),
            'configd' => $configd,
            'name' => 'os_turn_rs',
            'pidfile' => '/var/run/os_turn_rs.pid',
        ];
    } else {
        $services[] = [
            'description' => gettext('STUN/TURN Server (coturn)'),
            'configd' => $configd,
            'name' => 'turnserver',
        ];
    }
    return $services;
}
