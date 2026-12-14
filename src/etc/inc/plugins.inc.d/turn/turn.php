<?php

/*
 * Copyright (C) 2026 Andy
 * All rights reserved.
 */

namespace OPNsense\Turn\Services;

class Turn
{
    /**
     * register the STUN/TURN service with the dashboard services widget
     */
    public function services()
    {
        $services = array();
        $services[] = array(
            'description' => gettext('STUN/TURN Server'),
            'configd' => 'turn service restart',
            'id' => 'turn',
            'name' => 'turnserver',
        );
        return $services;
    }
}
