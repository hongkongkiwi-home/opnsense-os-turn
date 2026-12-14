<?php

/*
 * Copyright (C) 2026 Andy
 * All rights reserved.
 */

namespace OPNsense\Turn\Api;

use OPNsense\Base\ApiControllerBase;
use OPNsense\Core\Backend;

class ServiceController extends ApiControllerBase
{
    /**
     * start turnserver service
     */
    public function startAction()
    {
        if ($this->request->isPost()) {
            $backend = new Backend();
            $response = $backend->configdRun("turn service start");
            return array("response" => $response);
        }
        return array("response" => "");
    }

    /**
     * stop turnserver service
     */
    public function stopAction()
    {
        if ($this->request->isPost()) {
            $backend = new Backend();
            $response = $backend->configdRun("turn service stop");
            return array("response" => $response);
        }
        return array("response" => "");
    }

    /**
     * restart turnserver service
     */
    public function restartAction()
    {
        if ($this->request->isPost()) {
            $backend = new Backend();
            $response = $backend->configdRun("turn service restart");
            return array("response" => $response);
        }
        return array("response" => "");
    }

    /**
     * get status of turnserver
     */
    public function statusAction()
    {
        $backend = new Backend();
        $response = $backend->configdRun("turn service status");
        return array("response" => $response);
    }

    /**
     * reconfigure turnserver, regenerate config and restart
     */
    public function reconfigureAction()
    {
        if ($this->request->isPost()) {
            $backend = new Backend();
            // setup.sh renders both engine configs + the engine marker file
            $backend->configdRun("turn service setup");
            $response = $backend->configdRun("turn service restart");
            return array("response" => $response);
        }
        return array("response" => "");
    }
}
